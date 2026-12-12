use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use slint::{FilterModel, Model, ModelRc, Timer, VecModel};

slint::include_modules!();

const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x
    }
}

struct NewHost {
    region: &'static str,
    cpu: i32,
    online: bool,
}

fn worker(ui: slint::Weak<AppWindow>, paused: Arc<AtomicBool>) {
    let mut rng = Rng(0x2545F491);
    for batch in 0..20 {
        std::thread::sleep(Duration::from_millis(100));
        let hosts: Vec<NewHost> = (0..500)
            .map(|_| NewHost {
                region: REGIONS[(rng.next() % 5) as usize],
                cpu: (rng.next() % 101) as i32,
                online: rng.next() % 10 != 0,
            })
            .collect();
        let first = batch * 500;
        ui.upgrade_in_event_loop(move |ui| {
            let count = with_hosts(&ui, |model| {
                for (i, h) in hosts.into_iter().enumerate() {
                    let id = first + i;
                    model.push(Host {
                        id: id as i32,
                        name: format!("host-{id}").into(),
                        region: h.region.into(),
                        cpu: h.cpu,
                        online: h.online,
                        history: ModelRc::new(VecModel::from(vec![h.cpu; 30])),
                    });
                }
                model.row_count()
            });
            ui.set_loaded(count as i32);
            ui.set_loading(count < 10000);
            update_summary(&ui);
        })
        .unwrap();
    }
    loop {
        std::thread::sleep(Duration::from_millis(100));
        if paused.load(Ordering::Relaxed) {
            continue;
        }
        let updates: Vec<(usize, i32)> = (0..200)
            .map(|_| ((rng.next() % 10000) as usize, (rng.next() % 101) as i32))
            .collect();
        if ui
            .upgrade_in_event_loop(move |ui| {
                with_hosts(&ui, |model| {
                    for (idx, cpu) in updates {
                        let mut host = model.row_data(idx).unwrap();
                        let history = host
                            .history
                            .as_any()
                            .downcast_ref::<VecModel<i32>>()
                            .unwrap();
                        history.remove(0);
                        history.push(cpu);
                        host.cpu = cpu;
                        model.set_row_data(idx, host);
                    }
                });
                update_summary(&ui);
            })
            .is_err()
        {
            return;
        }
    }
}

fn with_hosts<R>(ui: &AppWindow, f: impl FnOnce(&VecModel<Host>) -> R) -> R {
    f(ui.get_all_hosts().as_any().downcast_ref().unwrap())
}

fn update_summary(ui: &AppWindow) {
    let (mut online, mut sum, mut alerts) = (0, 0, 0);
    with_hosts(ui, |model| {
        for h in model.iter().filter(|h| h.online) {
            online += 1;
            sum += h.cpu;
            alerts += (h.cpu > 90) as i32;
        }
    });
    ui.set_online(online);
    ui.set_avg_cpu(if online > 0 { sum / online } else { 0 });
    ui.set_alerts(alerts);
}

fn main() {
    let start = Instant::now();
    let bench_mode = std::env::var_os("UIBENCH").is_some();
    if bench_mode {
        phase("load", start);
    }
    let ui = AppWindow::new().unwrap();

    let all = Rc::new(VecModel::<Host>::default());
    ui.set_all_hosts(all.clone().into());
    let weak = ui.as_weak();
    let filtered = Rc::new(FilterModel::new(all, move |h: &Host| {
        h.name
            .contains(weak.upgrade().unwrap().get_filter().as_str())
    }));
    ui.set_hosts(filtered.clone().into());
    ui.on_filter_edited(move |_| filtered.reset());

    let paused = Arc::new(AtomicBool::new(false));
    let weak = ui.as_weak();
    let worker_paused = paused.clone();
    std::thread::spawn(move || worker(weak, worker_paused));

    if bench_mode {
        bench(&ui, start, paused);
    }
    ui.run().unwrap();
}

fn phase(name: &str, start: Instant) {
    println!("UIBENCH {name} {:.3}", start.elapsed().as_secs_f64());
}

fn bench(ui: &AppWindow, start: Instant, paused: Arc<AtomicBool>) {
    let at = |t: f64, f: Box<dyn FnOnce(AppWindow)>| {
        let weak = ui.as_weak();
        let delay = Duration::from_secs_f64(t).saturating_sub(start.elapsed());
        Timer::single_shot(delay, move || f(weak.upgrade().unwrap()));
    };
    let phase = move |name: &str| phase(name, start);
    at(2.5, Box::new(move |_| phase("live")));
    at(8.0, Box::new(move |_| phase("filter")));
    for (i, text) in ["h", "ho", "hos", "host", "host-", "host-7"]
        .into_iter()
        .enumerate()
    {
        at(
            8.0 + 0.2 * i as f64,
            Box::new(move |ui| {
                ui.set_filter(text.into());
                ui.invoke_filter_edited(text.into());
            }),
        );
    }
    let open_first = |ui: AppWindow| {
        let id = ui.get_hosts().row_data(0).unwrap().id;
        ui.set_selected(id);
        ui.set_drawer_open(true);
    };
    at(
        10.0,
        Box::new(move |ui| {
            phase("drawer");
            open_first(ui);
        }),
    );
    at(12.0, Box::new(|ui| ui.set_drawer_open(false)));
    at(13.0, Box::new(open_first));
    at(
        14.0,
        Box::new(move |ui| {
            phase("idle");
            paused.store(true, Ordering::Relaxed);
            ui.set_drawer_open(false);
            ui.set_page(2);
        }),
    );
    at(
        20.0,
        Box::new(move |_| {
            phase("exit");
            slint::quit_event_loop().unwrap();
        }),
    );
}
