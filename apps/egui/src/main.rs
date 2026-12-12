use std::collections::VecDeque;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::thread;
use std::time::{Duration, Instant};

use eframe::egui::{
    self, Align, Color32, ComboBox, Frame, Id, Layout, Margin, ProgressBar, Rect, RichText, Sense,
    Slider, TextEdit, Theme, UiBuilder, emath::easing, pos2, vec2,
};

const TOTAL: usize = 10_000;
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
const ALL_REGIONS: [&str; 6] = [
    "All",
    "eu-west",
    "eu-central",
    "us-east",
    "us-west",
    "ap-south",
];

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
    bar_from: f32,
    bar_start: f64,
}

impl Host {
    fn bar_fill(&self, now: f64) -> (f32, bool) {
        let t = ((now - self.bar_start) / 0.2).clamp(0.0, 1.0) as f32;
        let fill = self.bar_from + (self.cpu as f32 - self.bar_from) * easing::cubic_out(t);
        (fill, t < 1.0)
    }
}

enum Msg {
    Batch(Vec<Host>),
    Updates(Vec<(usize, u32)>),
}

fn worker(tx: Sender<Msg>, ctx: egui::Context, paused: Arc<AtomicBool>) {
    let mut rng = Rng(0x2545F491);
    for batch in 0..20 {
        thread::sleep(Duration::from_millis(100));
        let hosts = (batch * 500..(batch + 1) * 500)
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
                    bar_from: cpu as f32,
                    bar_start: f64::NEG_INFINITY,
                }
            })
            .collect();
        if tx.send(Msg::Batch(hosts)).is_err() {
            return;
        }
        ctx.request_repaint();
    }
    loop {
        thread::sleep(Duration::from_millis(100));
        if paused.load(Ordering::Relaxed) {
            continue;
        }
        let updates = (0..200)
            .map(|_| ((rng.next() % TOTAL as u32) as usize, rng.next() % 101))
            .collect();
        if tx.send(Msg::Updates(updates)).is_err() {
            return;
        }
        ctx.request_repaint();
    }
}

#[derive(PartialEq, Clone, Copy)]
enum Page {
    Hosts,
    Settings,
    About,
}

struct Palette {
    background: Color32,
    surface: Color32,
    text: Color32,
    muted: Color32,
    accent: Color32,
    ok: Color32,
    alert: Color32,
    offline: Color32,
}

const LIGHT: Palette = Palette {
    background: Color32::from_rgb(0xf5, 0xf6, 0xf8),
    surface: Color32::from_rgb(0xff, 0xff, 0xff),
    text: Color32::from_rgb(0x1d, 0x23, 0x30),
    muted: Color32::from_rgb(0x5b, 0x63, 0x72),
    accent: Color32::from_rgb(0x3b, 0x6c, 0xf6),
    ok: Color32::from_rgb(0x2f, 0xa8, 0x6b),
    alert: Color32::from_rgb(0xe5, 0x48, 0x4d),
    offline: Color32::from_rgb(0x9a, 0xa1, 0xad),
};

const DARK: Palette = Palette {
    background: Color32::from_rgb(0x15, 0x17, 0x1c),
    surface: Color32::from_rgb(0x1f, 0x22, 0x29),
    text: Color32::from_rgb(0xe6, 0xe8, 0xee),
    muted: Color32::from_rgb(0x9a, 0xa1, 0xad),
    accent: Color32::from_rgb(0x5b, 0x86, 0xff),
    ok: Color32::from_rgb(0x2f, 0xa8, 0x6b),
    alert: Color32::from_rgb(0xe5, 0x48, 0x4d),
    offline: Color32::from_rgb(0x5b, 0x63, 0x72),
};

fn visuals(mut v: egui::Visuals, p: &Palette) -> egui::Visuals {
    v.panel_fill = p.surface;
    v.extreme_bg_color = p.background;
    v.window_fill = p.surface;
    v.widgets.noninteractive.fg_stroke.color = p.text;
    v.widgets.inactive.fg_stroke.color = p.text;
    v.selection.bg_fill = p.accent;
    v.selection.stroke.color = Color32::WHITE;
    v
}

struct Bench {
    start: Instant,
    step: usize,
}

struct FleetApp {
    rx: Receiver<Msg>,
    paused: Arc<AtomicBool>,
    hosts: Vec<Host>,
    page: Page,
    dark: bool,
    filter: String,
    selected: Option<usize>,
    drawer_open: bool,
    display_name: String,
    refresh_rate: u32,
    show_offline: bool,
    region: &'static str,
    bench: Option<Bench>,
}

impl FleetApp {
    fn new(cc: &eframe::CreationContext<'_>, start: Instant) -> Self {
        let ctx = &cc.egui_ctx;
        ctx.set_visuals_of(Theme::Light, visuals(egui::Visuals::light(), &LIGHT));
        ctx.set_visuals_of(Theme::Dark, visuals(egui::Visuals::dark(), &DARK));
        ctx.set_theme(Theme::Light);

        let (tx, rx) = channel();
        let paused = Arc::new(AtomicBool::new(false));
        let (c, p) = (ctx.clone(), paused.clone());
        thread::spawn(move || worker(tx, c, p));

        Self {
            rx,
            paused,
            hosts: Vec::with_capacity(TOTAL),
            page: Page::Hosts,
            dark: false,
            filter: String::new(),
            selected: None,
            drawer_open: false,
            display_name: "Operator".into(),
            refresh_rate: 5,
            show_offline: true,
            region: "All",
            bench: std::env::var_os("UIBENCH").map(|_| Bench { start, step: 1 }),
        }
    }

    fn palette(&self) -> &'static Palette {
        if self.dark { &DARK } else { &LIGHT }
    }

    fn open(&mut self, idx: usize) {
        self.selected = Some(idx);
        self.drawer_open = true;
    }

    fn filtered(&self) -> Vec<usize> {
        (0..self.hosts.len())
            .filter(|&i| self.hosts[i].name.contains(&self.filter))
            .collect()
    }

    fn run_bench(&mut self, ctx: &egui::Context) {
        const STEPS: [f64; 14] = [
            0.0,
            2.5,
            8.0,
            8.2,
            8.4,
            8.6,
            8.8,
            9.0,
            10.0,
            12.0,
            13.0,
            14.0,
            20.0,
            f64::INFINITY,
        ];
        let Some(Bench { start, step }) = self.bench else {
            return;
        };
        let mut step = step;
        let now = start.elapsed().as_secs_f64();
        while now >= STEPS[step] {
            let phase = match step {
                1 => "live",
                2 => "filter",
                8 => "drawer",
                11 => "idle",
                12 => "exit",
                _ => "",
            };
            if !phase.is_empty() {
                println!("UIBENCH {phase} {:.3}", start.elapsed().as_secs_f64());
            }
            match step {
                2..=7 => self.filter = "host-7"[..step - 1].to_string(),
                8 | 10 => {
                    if let Some(&idx) = self.filtered().first() {
                        self.open(idx);
                    }
                }
                9 => self.drawer_open = false,
                11 => {
                    self.paused.store(true, Ordering::Relaxed);
                    self.drawer_open = false;
                    self.page = Page::About;
                }
                12 => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                _ => {}
            }
            step += 1;
        }
        self.bench = Some(Bench { start, step });
        if STEPS[step].is_finite() {
            ctx.request_repaint_after(Duration::from_secs_f64(STEPS[step] - now));
        }
    }

    fn top_bar(&mut self, ui: &mut egui::Ui) {
        let rect = ui.max_rect();
        ui.label(RichText::new("Fleet").heading().strong());
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if ui.toggle_value(&mut self.dark, "Dark").changed() {
                ui.ctx()
                    .set_theme(if self.dark { Theme::Dark } else { Theme::Light });
            }
        });
        ui.put(
            Rect::from_center_size(rect.center(), vec2(280.0, 24.0)),
            TextEdit::singleline(&mut self.filter).hint_text("Filter hosts"),
        );
    }

    fn sidebar(&mut self, ui: &mut egui::Ui) {
        ui.with_layout(Layout::top_down_justified(Align::LEFT), |ui| {
            for (page, label) in [
                (Page::Hosts, "Hosts"),
                (Page::Settings, "Settings"),
                (Page::About, "About"),
            ] {
                ui.selectable_value(&mut self.page, page, label);
            }
        });
    }

    fn settings(&mut self, ui: &mut egui::Ui) {
        ui.heading("Settings");
        ui.add_space(8.0);
        let surface = self.palette().surface;
        Frame::new()
            .fill(surface)
            .corner_radius(6)
            .inner_margin(16)
            .show(ui, |ui| {
                egui::Grid::new("settings")
                    .num_columns(2)
                    .spacing([16.0, 12.0])
                    .show(ui, |ui| {
                        ui.label("Display name");
                        ui.text_edit_singleline(&mut self.display_name);
                        ui.end_row();
                        ui.label("Refresh rate");
                        ui.add(Slider::new(&mut self.refresh_rate, 1..=10));
                        ui.end_row();
                        ui.label("");
                        ui.checkbox(&mut self.show_offline, "Show offline hosts");
                        ui.end_row();
                        ui.label("Region");
                        ComboBox::from_id_salt("region")
                            .selected_text(self.region)
                            .show_ui(ui, |ui| {
                                for r in ALL_REGIONS {
                                    ui.selectable_value(&mut self.region, r, r);
                                }
                            });
                        ui.end_row();
                    });
            });
    }

    fn about(&mut self, ui: &mut egui::Ui) {
        ui.heading("About");
        ui.add_space(8.0);
        ui.label(
            "Fleet monitor is a small test app. The same specification is implemented in \
             several Rust UI frameworks to compare code size, effort and runtime cost.",
        );
        ui.add_space(8.0);
        ui.label(
            "Hosts load in the background, update live and animate. Nothing here talks to a \
             real network: the data comes from a seeded generator.",
        );
    }

    fn hosts_page(&mut self, ui: &mut egui::Ui) {
        let p = self.palette();
        let now = ui.input(|i| i.time);
        let page_rect = ui.max_rect().expand(16.0);

        let loaded = self.hosts.len();
        if loaded < TOTAL {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label(format!("Loading {loaded} / {TOTAL}"));
                ui.add(ProgressBar::new(loaded as f32 / TOTAL as f32).fill(p.accent));
            });
            ui.add_space(8.0);
        }

        let online: Vec<&Host> = self.hosts.iter().filter(|h| h.online).collect();
        let avg = online.iter().map(|h| h.cpu).sum::<u32>() / online.len().max(1) as u32;
        let alerts = online.iter().filter(|h| h.cpu > 90).count();
        let cards = [
            ("Hosts", loaded.to_string()),
            ("Online", online.len().to_string()),
            ("Avg CPU", format!("{avg}%")),
            ("Alerts", alerts.to_string()),
        ];
        ui.columns(4, |cols| {
            for (ui, (label, value)) in cols.iter_mut().zip(cards) {
                Frame::new()
                    .fill(p.surface)
                    .corner_radius(6)
                    .inner_margin(12)
                    .show(ui, |ui| {
                        ui.set_min_size(vec2(ui.available_width(), 88.0 - 24.0));
                        ui.label(RichText::new(label).small().color(p.muted));
                        ui.label(RichText::new(value).size(28.0).strong());
                    });
            }
        });
        ui.add_space(8.0);

        let rows = self.filtered();
        let mut clicked = None;
        let mut animating = false;
        egui::ScrollArea::vertical().auto_shrink(false).show_rows(
            ui,
            32.0,
            rows.len(),
            |ui, range| {
                for &idx in &rows[range] {
                    let h = &self.hosts[idx];
                    let (rect, resp) =
                        ui.allocate_exact_size(vec2(ui.available_width(), 32.0), Sense::click());
                    let bg = if resp.hovered() {
                        ui.visuals().widgets.hovered.weak_bg_fill
                    } else {
                        p.surface
                    };
                    ui.painter().rect_filled(rect, 4, bg);
                    if resp.clicked() {
                        clicked = Some(idx);
                    }

                    let dot = if !h.online {
                        p.offline
                    } else if h.cpu > 90 {
                        animating = true;
                        let phase = (now % 1.0) as f32 * std::f32::consts::TAU;
                        p.alert.gamma_multiply(0.65 + 0.35 * phase.cos())
                    } else {
                        p.ok
                    };
                    ui.painter()
                        .circle_filled(rect.left_center() + vec2(17.0, 0.0), 5.0, dot);

                    let (fill, tweening) = h.bar_fill(now);
                    animating |= tweening && h.online;

                    let inner = rect.with_min_x(rect.left() + 32.0);
                    ui.scope_builder(
                        UiBuilder::new()
                            .max_rect(inner)
                            .layout(Layout::left_to_right(Align::Center)),
                        |ui| {
                            column(ui, 120.0, |ui| ui.label(&h.name));
                            column(ui, 120.0, |ui| {
                                ui.label(RichText::new(h.region).color(p.muted))
                            });
                            let cpu = if h.online {
                                format!("{}%", h.cpu)
                            } else {
                                "—".into()
                            };
                            column(ui, 48.0, |ui| ui.label(cpu));
                            if h.online {
                                let color = if h.cpu > 90 { p.alert } else { p.accent };
                                ui.add(
                                    ProgressBar::new(fill / 100.0)
                                        .fill(color)
                                        .desired_width(160.0)
                                        .desired_height(8.0),
                                );
                            } else {
                                let (track, _) =
                                    ui.allocate_exact_size(vec2(160.0, 8.0), Sense::hover());
                                let bg = ui.visuals().extreme_bg_color;
                                ui.painter().rect_filled(track, 4, bg);
                            }
                        },
                    );
                }
            },
        );
        if animating {
            ui.ctx().request_repaint();
        }
        if let Some(idx) = clicked {
            self.open(idx);
        }

        self.drawer(ui, page_rect);
    }

    fn drawer(&mut self, ui: &mut egui::Ui, page_rect: Rect) {
        let p = self.palette();
        let t = ui.ctx().animate_bool_with_time_and_easing(
            Id::unique("drawer"),
            self.drawer_open,
            0.25,
            easing::cubic_out,
        );
        let Some(idx) = self.selected.filter(|_| t > 0.0) else {
            return;
        };
        let left = page_rect.right() - 360.0 * t;
        let rect = Rect::from_min_max(
            pos2(left, page_rect.top()),
            pos2(left + 360.0, page_rect.bottom()),
        );
        let mut close = false;
        ui.scope_builder(
            UiBuilder::new().max_rect(rect).sense(Sense::click()),
            |ui| {
                ui.set_clip_rect(page_rect);
                Frame::new()
                    .fill(p.surface)
                    .stroke(ui.visuals().widgets.noninteractive.bg_stroke)
                    .inner_margin(Margin::same(16))
                    .show(ui, |ui| {
                        ui.set_min_size(ui.available_size());
                        let h = &self.hosts[idx];
                        ui.horizontal(|ui| {
                            ui.heading(&h.name);
                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                close = ui.button("Close").clicked();
                            });
                        });
                        ui.label(RichText::new(h.region).color(p.muted));
                        ui.label(if h.online {
                            "Status: online"
                        } else {
                            "Status: offline"
                        });
                        ui.label(format!("CPU: {}%", h.cpu));
                        ui.add_space(12.0);
                        let (chart, _) = ui
                            .allocate_exact_size(vec2(ui.available_width(), 120.0), Sense::hover());
                        let w = chart.width() / 30.0;
                        for (i, &v) in h.history.iter().enumerate() {
                            let x = chart.left() + i as f32 * w;
                            let bar = Rect::from_min_max(
                                pos2(x + 1.0, chart.bottom() - 120.0 * v as f32 / 100.0),
                                pos2(x + w - 1.0, chart.bottom()),
                            );
                            ui.painter().rect_filled(bar, 0, p.accent);
                        }
                    });
            },
        );
        if close {
            self.drawer_open = false;
        }
    }
}

fn column(ui: &mut egui::Ui, width: f32, add: impl FnOnce(&mut egui::Ui) -> egui::Response) {
    let size = vec2(width, ui.available_height());
    ui.allocate_ui_with_layout(size, Layout::left_to_right(Align::Center), |ui| {
        ui.set_min_width(width);
        add(ui);
    });
}

impl eframe::App for FleetApp {
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let now = ctx.input(|i| i.time);
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Batch(batch) => self.hosts.extend(batch),
                Msg::Updates(updates) => {
                    for (idx, cpu) in updates {
                        let h = &mut self.hosts[idx];
                        h.bar_from = h.bar_fill(now).0;
                        h.bar_start = now;
                        h.cpu = cpu;
                        h.history.pop_front();
                        h.history.push_back(cpu);
                    }
                }
            }
        }
        self.run_bench(ctx);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let p = self.palette();
        egui::Panel::top("top")
            .exact_size(56.0)
            .frame(Frame::side_top_panel(ui.style()).inner_margin(Margin::symmetric(16, 0)))
            .show(ui, |ui| {
                ui.set_height(ui.available_height());
                ui.with_layout(Layout::left_to_right(Align::Center), |ui| self.top_bar(ui));
            });
        egui::Panel::left("nav")
            .exact_size(200.0)
            .resizable(false)
            .show(ui, |ui| {
                ui.add_space(8.0);
                self.sidebar(ui);
            });
        egui::CentralPanel::default()
            .frame(
                Frame::central_panel(ui.style())
                    .fill(p.background)
                    .inner_margin(16),
            )
            .show(ui, |ui| match self.page {
                Page::Hosts => self.hosts_page(ui),
                Page::Settings => self.settings(ui),
                Page::About => self.about(ui),
            });
    }
}

fn main() -> eframe::Result {
    let start = Instant::now();
    if std::env::var_os("UIBENCH").is_some() {
        println!("UIBENCH load 0.000");
    }
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("uibench-egui")
            .with_inner_size([1280.0, 800.0]),
        ..Default::default()
    };
    eframe::run_native(
        "uibench-egui",
        options,
        Box::new(move |cc| Ok(Box::new(FleetApp::new(cc, start)))),
    )
}
