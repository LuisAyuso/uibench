use std::collections::VecDeque;
use std::sync::{Arc, Mutex, MutexGuard, OnceLock};
use std::thread;
use std::time::Duration;

use dfui::anim::ease;
use dfui::model::Keyed;
use dfui::taffy::{AlignItems, AvailableSpace, FlexDirection, JustifyContent, Size, Style};
use dfui::widgets::{
    Styled, button, column, container, dropdown, heading, list, progress, row, slider, spacer,
    spinner, text, text_input, toggle, watch,
};
use dfui::{
    Animated, App, Color, Element, Event, EventCx, Ink, Instant, Layer, Notifier, PaintCx,
    Placement, Role, Shadow, State, Text, Theme, Widget,
};

const TOTAL: usize = 10_000;
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
const REGION_CHOICES: [&str; 6] = [
    "All",
    "eu-west",
    "eu-central",
    "us-east",
    "us-west",
    "ap-south",
];
const DRAWER_WIDTH: f32 = 360.0;
const OK: Color = Color::hex(0x2fa86b);
const ALERT: Color = Color::hex(0xe5484d);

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

struct Host {
    name: String,
    region: &'static str,
    cpu: u32,
    online: bool,
    history: VecDeque<u32>,
}

#[derive(Clone, Copy, PartialEq)]
enum Nav {
    Hosts,
    Settings,
    About,
}

struct Ui {
    dark: bool,
    nav: Nav,
    filter: String,
    selected: usize,
    drawer_open: bool,
    display_name: String,
    refresh: f32,
    show_offline: bool,
    region: usize,
}

struct Model {
    hosts: Vec<Host>,
    paused: bool,
    ui: Ui,
}

#[derive(Clone)]
struct Store {
    model: Arc<Mutex<Model>>,
    notifier: Notifier,
}

impl Store {
    fn lock(&self) -> MutexGuard<'_, Model> {
        self.model.lock().unwrap()
    }
    fn update(&self, f: impl FnOnce(&mut Model)) {
        f(&mut self.lock());
        self.notifier.notify();
    }
}

fn worker(store: Store) {
    let mut rng = Rng(0x2545F491);
    for batch in 0..20 {
        thread::sleep(Duration::from_millis(100));
        let hosts: Vec<Host> = (batch * 500..(batch + 1) * 500)
            .map(|i| {
                let region = REGIONS[(rng.next() % 5) as usize];
                let cpu = rng.next() % 101;
                let online = rng.next() % 10 != 0;
                Host {
                    name: format!("host-{i}"),
                    region,
                    cpu,
                    online,
                    history: std::iter::repeat_n(cpu, 30).collect(),
                }
            })
            .collect();
        store.update(|m| m.hosts.extend(hosts));
    }
    loop {
        thread::sleep(Duration::from_millis(100));
        if store.lock().paused {
            return;
        }
        let changes: Vec<(usize, u32)> = (0..200)
            .map(|_| ((rng.next() % TOTAL as u32) as usize, rng.next() % 101))
            .collect();
        store.update(|m| {
            for (i, cpu) in changes {
                let h = &mut m.hosts[i];
                h.cpu = cpu;
                h.history.pop_front();
                h.history.push_back(cpu);
            }
        });
    }
}

fn first_listed(m: &Model) -> Option<usize> {
    m.hosts.iter().position(|h| h.name.contains(&m.ui.filter))
}

fn bench(store: Store, start: Instant) {
    let at = |t: f64| {
        thread::sleep(
            (start + Duration::from_secs_f64(t)).saturating_duration_since(Instant::now()),
        )
    };
    let phase = |name: &str| println!("UIBENCH {name} {:.3}", start.elapsed().as_secs_f64());
    let open = |m: &mut Model| {
        if let Some(i) = first_listed(m) {
            m.ui.selected = i;
            m.ui.drawer_open = true;
        }
    };
    at(2.5);
    phase("live");
    at(8.0);
    phase("filter");
    for (k, f) in ["h", "ho", "hos", "host", "host-", "host-7"]
        .into_iter()
        .enumerate()
    {
        at(8.0 + 0.2 * k as f64);
        store.update(|m| m.ui.filter = f.into());
    }
    at(10.0);
    phase("drawer");
    store.update(open);
    at(12.0);
    store.update(|m| m.ui.drawer_open = false);
    at(13.0);
    store.update(open);
    at(14.0);
    phase("idle");
    store.update(|m| {
        m.paused = true;
        m.ui.drawer_open = false;
        m.ui.nav = Nav::About;
    });
    at(20.0);
    phase("exit");
    std::process::exit(0);
}

fn theme(dark: bool) -> Theme {
    let c = Color::hex;
    if dark {
        Theme {
            background: c(0x15171c),
            surface: c(0x1f2229),
            ink: c(0xe6e8ee),
            muted: c(0x9aa1ad),
            accent: c(0x5b86ff),
            selected: c(0x2a3350),
            track: c(0x353a45),
            outline: c(0x5b6372),
            divider: c(0x353a45),
            inverse: c(0xe6e8ee),
            on_inverse: c(0x15171c),
            ..Theme::default()
        }
    } else {
        Theme {
            background: c(0xf5f6f8),
            surface: c(0xffffff),
            ink: c(0x1d2330),
            muted: c(0x5b6372),
            accent: c(0x3b6cf6),
            ..Theme::default()
        }
    }
}

/// A 10 px status dot; `pulse` fades it 1 → 0.3 → 1 every second.
struct Dot {
    color: Color,
    pulse: bool,
}

impl Widget for Dot {
    fn measure(&self, _: Size<Option<f32>>, _: Size<AvailableSpace>, _: &Text) -> Size<f32> {
        Size {
            width: 10.0,
            height: 10.0,
        }
    }
    fn paint(&self, cx: &mut PaintCx) {
        let mut color = self.color;
        if self.pulse {
            static EPOCH: OnceLock<Instant> = OnceLock::new();
            let t = cx
                .now
                .saturating_duration_since(*EPOCH.get_or_init(Instant::now));
            let a = 0.65 + 0.35 * (t.as_secs_f32() * std::f32::consts::TAU).cos();
            color = color.alpha(a);
            cx.request_frame();
        }
        cx.fill(cx.rect, 5.0, color);
    }
}

/// A panel sliding in over the right edge of its parent while `open`.
struct SidePanel {
    open: bool,
    child: [Element; 1],
}

fn shown(state: &mut State, open: bool, now: Instant) -> f32 {
    let t = state.get::<Animated<f32>>();
    t.to(
        if open { 1.0 } else { 0.0 },
        now,
        Duration::from_millis(250),
        ease::out_cubic,
    );
    t.get(now)
}

impl Widget for SidePanel {
    fn layer(&self) -> Option<Layer> {
        Some(Layer::Parent)
    }
    fn style(&self) -> Style {
        Style {
            flex_direction: FlexDirection::Row,
            justify_content: JustifyContent::FLEX_END,
            ..Style::default()
        }
    }
    fn children(&self) -> &[Element] {
        &self.child
    }
    fn scroll(&self, state: &mut State, _: Placement, now: Instant) -> Option<(f32, f32)> {
        let t = shown(state, self.open, now);
        Some((-(1.0 - t) * (DRAWER_WIDTH + 24.0), 0.0))
    }
    fn paint(&self, cx: &mut PaintCx) {
        if cx.state.get::<Animated<f32>>().running(cx.now) {
            cx.request_placement();
        }
    }
    fn event(&self, ev: &Event, cx: &mut EventCx) {
        let x = match *ev {
            Event::PointerDown { x, y } | Event::PointerUp { x, y } | Event::Wheel { x, y, .. }
                if cx.hit(x, y) =>
            {
                x
            }
            _ => return,
        };
        let t = shown(cx.state, self.open, cx.now);
        if x >= cx.rect.x + cx.rect.w - DRAWER_WIDTH * t {
            cx.stop();
        }
    }
}

#[derive(Clone)]
struct Row {
    index: usize,
    name: String,
    region: &'static str,
    cpu: u32,
    online: bool,
}

impl Keyed for Row {
    fn key(&self) -> u64 {
        self.index as u64
    }
}

fn host_row(r: &Row, dark: bool, store: &Store) -> Element {
    let offline = if dark {
        Color::hex(0x5b6372)
    } else {
        Color::hex(0x9aa1ad)
    };
    let alert = r.online && r.cpu > 90;
    let dot = Dot {
        color: if !r.online {
            offline
        } else if alert {
            ALERT
        } else {
            OK
        },
        pulse: alert,
    };
    let (cpu, fill) = match r.online {
        true => (format!("{}%", r.cpu), r.cpu as f32 / 100.0),
        false => ("—".into(), 0.0),
    };
    let bar = progress(fill).accent(if alert {
        Ink::from(ALERT)
    } else {
        Role::Accent.into()
    });
    let (s, index) = (store.clone(), r.index);
    button(
        row([
            Element::new(dot),
            text(r.name.clone())
                .size(14.0)
                .max_lines(1)
                .width(110.0)
                .into(),
            text(r.region)
                .size(14.0)
                .color(Role::Muted)
                .max_lines(1)
                .width(100.0)
                .into(),
            text(cpu).size(14.0).max_lines(1).width(48.0).into(),
            bar.width(160.0).height(6.0).into(),
        ])
        .gap(12.0)
        .align(AlignItems::CENTER),
    )
    .list_item()
    .height(32.0)
    .padding_xy(12.0, 0.0)
    .on_click(move |_| {
        s.update(|m| {
            m.ui.selected = index;
            m.ui.drawer_open = true;
        })
    })
    .into()
}

fn card(label: &str, value: String) -> Element {
    container(
        column([
            text(label).size(13.0).color(Role::Muted).into(),
            text(value).size(28.0).into(),
        ])
        .gap(6.0),
    )
    .bg(Role::Surface)
    .radius(8.0)
    .padding(16.0)
    .height(88.0)
    .grow(1.0)
    .into()
}

fn drawer(m: &Model, store: &Store) -> Element {
    let h = m.hosts.get(m.ui.selected);
    let mut body = column([]).gap(10.0);
    if let Some(h) = h {
        let status = if h.online { "online" } else { "offline" };
        let accent = if m.ui.dark {
            Color::hex(0x5b86ff)
        } else {
            Color::hex(0x3b6cf6)
        };
        let bars = h.history.iter().map(|&v| {
            let c = if v > 90 { ALERT } else { accent };
            container(column([]))
                .bg(c)
                .width(7.0)
                .height(v as f32 * 1.2)
                .into()
        });
        body = body
            .child(text(h.name.clone()).size(22.0))
            .child(text(format!("Region: {}", h.region)).color(Role::Muted))
            .child(text(format!("Status: {status}")))
            .child(text(format!("CPU: {}%", h.cpu)))
            .child(row(bars).gap(3.0).height(120.0).align(AlignItems::FLEX_END));
    }
    let s = store.clone();
    let panel = container(
        body.child(spacer().grow(1.0))
            .child(button(text("Close")).on_click(move |_| s.update(|m| m.ui.drawer_open = false))),
    )
    .bg(Role::Surface)
    .content(Role::Ink)
    .padding(20.0)
    .width(DRAWER_WIDTH)
    .shadow(Shadow {
        color: Color::BLACK.alpha(0.25),
        offset: (0.0, 0.0),
        blur: 16.0,
    });
    Element::new(SidePanel {
        open: m.ui.drawer_open,
        child: [panel.into()],
    })
}

fn hosts_page(m: &Model, store: &Store) -> Element {
    let loaded = m.hosts.len();
    let online: Vec<u32> = m.hosts.iter().filter(|h| h.online).map(|h| h.cpu).collect();
    let avg = match online.len() {
        0 => 0,
        n => online.iter().sum::<u32>() / n as u32,
    };
    let alerts = online.iter().filter(|&&c| c > 90).count();
    let rows: Vec<Row> = m
        .hosts
        .iter()
        .enumerate()
        .filter(|(_, h)| h.name.contains(&m.ui.filter))
        .map(|(index, h)| Row {
            index,
            name: h.name.clone(),
            region: h.region,
            cpu: h.cpu,
            online: h.online,
        })
        .collect();
    let (dark, s) = (m.ui.dark, store.clone());
    let mut page = column([]).gap(12.0).padding(16.0).fill();
    if loaded < TOTAL {
        page = page.child(
            row([
                spinner().size(20.0).into(),
                text(format!("Loading {loaded} / {TOTAL}"))
                    .size(14.0)
                    .into(),
                progress(loaded as f32 / TOTAL as f32).grow(1.0).into(),
            ])
            .gap(12.0)
            .align(AlignItems::CENTER),
        );
    }
    page.child(
        row([
            card("Hosts", loaded.to_string()),
            card("Online", online.len().to_string()),
            card("Avg CPU", format!("{avg}%")),
            card("Alerts", alerts.to_string()),
        ])
        .gap(12.0),
    )
    .child(list(rows, move |r: &Row| host_row(r, dark, &s)).fill())
    .child(drawer(m, store))
    .into()
}

fn labeled(label: &str, e: impl Into<Element>) -> Element {
    column([text(label).size(14.0).color(Role::Muted).into(), e.into()])
        .gap(6.0)
        .into()
}

fn settings_page(ui: &Ui, store: &Store) -> Element {
    let (s1, s2, s3, s4) = (store.clone(), store.clone(), store.clone(), store.clone());
    column([
        heading("Settings").into(),
        labeled(
            "Display name",
            text_input(ui.display_name.clone())
                .on_change(move |_, v| s1.update(|m| m.ui.display_name = v))
                .width(280.0),
        ),
        labeled(
            "Refresh rate",
            row([
                slider(ui.refresh, 1.0..=10.0)
                    .on_change(move |_, v: f32| s2.update(|m| m.ui.refresh = v.round()))
                    .width(240.0)
                    .into(),
                text(format!("{}", ui.refresh)).into(),
            ])
            .gap(12.0)
            .align(AlignItems::CENTER),
        ),
        row([
            toggle(ui.show_offline)
                .on_change(move |_, v| s3.update(|m| m.ui.show_offline = v))
                .into(),
            text("Show offline hosts").into(),
        ])
        .gap(12.0)
        .align(AlignItems::CENTER)
        .into(),
        labeled(
            "Region",
            dropdown(REGION_CHOICES, ui.region)
                .on_change(move |_, i| s4.update(|m| m.ui.region = i)),
        ),
    ])
    .gap(20.0)
    .padding(16.0)
    .fill()
    .into()
}

fn about_page() -> Element {
    column([
        heading("About").into(),
        text("Fleet monitor is a small test app. The same specification is implemented in several Rust UI frameworks to compare code size, effort and runtime cost.").into(),
        text("Hosts load in the background, update live and animate. Nothing here talks to a real network: the data comes from a seeded generator.").into(),
    ])
    .gap(16.0)
    .padding(16.0)
    .fill()
    .into()
}

fn view(store: &Store) -> Element {
    let m = store.lock();
    let ui = &m.ui;
    let (s1, s2) = (store.clone(), store.clone());
    let top = row([
        text("Fleet").size(20.0).into(),
        spacer().grow(1.0).into(),
        text_input(ui.filter.clone())
            .placeholder("Filter hosts")
            .on_change(move |_, v| s1.update(|m| m.ui.filter = v))
            .width(280.0)
            .into(),
        spacer().grow(1.0).into(),
        text("Dark").into(),
        toggle(ui.dark)
            .on_change(move |_, v| s2.update(|m| m.ui.dark = v))
            .into(),
    ])
    .gap(12.0)
    .align(AlignItems::CENTER)
    .padding_xy(16.0, 0.0)
    .height(56.0)
    .bg(Role::Surface);
    let nav = [
        ("Hosts", Nav::Hosts),
        ("Settings", Nav::Settings),
        ("About", Nav::About),
    ]
    .map(|(label, n)| {
        let s = store.clone();
        let item = button(text(label))
            .list_item()
            .on_click(move |_| s.update(|m| m.ui.nav = n));
        match ui.nav == n {
            true => item.color(Role::Accent),
            false => item,
        }
        .into()
    });
    let sidebar = column(nav)
        .gap(4.0)
        .padding(8.0)
        .width(200.0)
        .bg(Role::Surface);
    let page = match ui.nav {
        Nav::Hosts => hosts_page(&m, store),
        Nav::Settings => settings_page(ui, store),
        Nav::About => about_page(),
    };
    column([
        top.into(),
        row([sidebar.into(), container(page).fill().into()])
            .fill()
            .into(),
    ])
    .fill()
    .into()
}

struct Fleet(Store);

impl App for Fleet {
    fn view(&self) -> Element {
        let store = self.0.clone();
        watch(&self.0.notifier, move || view(&store)).fill().into()
    }
    fn theme(&self) -> Theme {
        theme(self.0.lock().ui.dark)
    }
    fn title(&self) -> String {
        "uibench-dfui".into()
    }
}

fn main() {
    let start = Instant::now();
    let store = Store {
        model: Arc::new(Mutex::new(Model {
            hosts: Vec::with_capacity(TOTAL),
            paused: false,
            ui: Ui {
                dark: false,
                nav: Nav::Hosts,
                filter: String::new(),
                selected: 0,
                drawer_open: false,
                display_name: "Operator".into(),
                refresh: 5.0,
                show_offline: true,
                region: 0,
            },
        })),
        notifier: Notifier::new(),
    };
    let s = store.clone();
    thread::spawn(move || worker(s));
    if std::env::var_os("UIBENCH").is_some() {
        println!("UIBENCH load {:.3}", start.elapsed().as_secs_f64());
        let s = store.clone();
        thread::spawn(move || bench(s, start));
    }
    dfui::run(Fleet(store));
}
