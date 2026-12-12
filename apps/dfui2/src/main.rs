use std::collections::VecDeque;
use std::rc::Rc;
use std::thread;
use std::time::{Duration, Instant};

use dfui::model::Keyed;
use dfui::taffy::{AlignItems, JustifyContent};
use dfui::widgets::{
    Styled, button, checkbox, column, container, dropdown, heading, list, progress, row,
    side_panel, slider, spacer, spinner, text, text_input, toggle,
};
use dfui::{App, Color, Element, Role, Store, Theme};

const TOTAL: usize = 10_000;
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
const REGION_OPTIONS: [&str; 6] = ["All", "eu-west", "eu-central", "us-east", "us-west", "ap-south"];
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

struct Model {
    hosts: Vec<Host>,
    filter: String,
    dark: bool,
    nav: Nav,
    detail: usize,
    drawer_open: bool,
    paused: bool,
    display_name: String,
    refresh: f32,
    show_offline: bool,
    region: usize,
}

impl Default for Model {
    fn default() -> Self {
        Model {
            hosts: Vec::new(),
            filter: String::new(),
            dark: false,
            nav: Nav::Hosts,
            detail: 0,
            drawer_open: false,
            paused: false,
            display_name: "Operator".into(),
            refresh: 5.0,
            show_offline: true,
            region: 0,
        }
    }
}

impl Model {
    fn first_listed(&self) -> Option<usize> {
        (0..self.hosts.len()).find(|i| format!("host-{i}").contains(&self.filter))
    }
}

#[derive(Clone)]
struct Line {
    idx: usize,
    region: &'static str,
    cpu: u32,
    online: bool,
}

impl Keyed for Line {
    fn key(&self) -> u64 {
        self.idx as u64
    }
}

fn worker(store: Store<Model>) {
    let mut rng = Rng(0x2545F491);
    for _ in 0..20 {
        thread::sleep(Duration::from_millis(100));
        let batch: Vec<Host> = (0..500)
            .map(|_| {
                let region = REGIONS[(rng.next() % 5) as usize];
                let cpu = rng.next() % 101;
                let online = rng.next() % 10 != 0;
                Host { region, cpu, online, history: VecDeque::from(vec![cpu; 30]) }
            })
            .collect();
        store.update(|m| m.hosts.extend(batch));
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
            for (idx, cpu) in changes {
                let h = &mut m.hosts[idx];
                h.cpu = cpu;
                h.history.pop_front();
                h.history.push_back(cpu);
            }
        });
    }
}

fn bench(store: Store<Model>, start: Instant) {
    let at = |t: f64, phase: Option<&str>| {
        let target = start + Duration::from_secs_f64(t);
        if let Some(d) = target.checked_duration_since(Instant::now()) {
            thread::sleep(d);
        }
        if let Some(p) = phase {
            println!("UIBENCH {p} {:.3}", start.elapsed().as_secs_f64());
        }
    };
    at(0.0, Some("load"));
    at(2.5, Some("live"));
    for (i, f) in ["h", "ho", "hos", "host", "host-", "host-7"].into_iter().enumerate() {
        at(8.0 + 0.2 * i as f64, (i == 0).then_some("filter"));
        store.update(|m| m.filter = f.into());
    }
    let open = |m: &mut Model| {
        if let Some(i) = m.first_listed() {
            m.detail = i;
            m.drawer_open = true;
        }
    };
    at(10.0, Some("drawer"));
    store.update(open);
    at(12.0, None);
    store.update(|m| m.drawer_open = false);
    at(13.0, None);
    store.update(open);
    at(14.0, Some("idle"));
    store.update(|m| {
        m.paused = true;
        m.drawer_open = false;
        m.nav = Nav::About;
    });
    at(20.0, Some("exit"));
    std::process::exit(0);
}

fn top_bar(s: &Store<Model>, m: &Model) -> Element {
    row([
        text("Fleet").size(20.0).into(),
        spacer().grow(1.0).into(),
        text_input(m.filter.clone())
            .placeholder("Filter hosts")
            .on_change(s.set(|m, v| m.filter = v))
            .width(280.0)
            .into(),
        spacer().grow(1.0).into(),
        text("Dark").into(),
        toggle(m.dark).on_change(s.set(|m, v| m.dark = v)).into(),
    ])
    .align(AlignItems::CENTER)
    .gap(12.0)
    .padding_xy(16.0, 0.0)
    .height(56.0)
    .bg(Role::Surface)
    .into()
}

fn sidebar(s: &Store<Model>, m: &Model) -> Element {
    let item = |label: &str, nav: Nav| -> Element {
        let b = button(text(label))
            .list_item()
            .on_click(s.with(move |m| m.nav = nav))
            .height(40.0);
        if m.nav == nav { b.color(Role::Accent) } else { b }.into()
    };
    column([
        item("Hosts", Nav::Hosts),
        item("Settings", Nav::Settings),
        item("About", Nav::About),
    ])
    .gap(4.0)
    .padding(8.0)
    .width(200.0)
    .bg(Role::Surface)
    .into()
}

fn card(label: &str, value: String) -> Element {
    column([
        text(label).size(13.0).color(Role::Muted).into(),
        text(value).size(28.0).into(),
    ])
    .justify(JustifyContent::CENTER)
    .gap(4.0)
    .padding_xy(16.0, 0.0)
    .height(88.0)
    .grow(1.0)
    .radius(8.0)
    .bg(Role::Surface)
    .into()
}

fn dot(color: Color, pulse: bool) -> Element {
    let d = container(spacer()).width(10.0).height(10.0).radius(5.0).bg(color);
    if pulse { d.pulse(Duration::from_secs(1)) } else { d }.into()
}

fn host_row(s: &Store<Model>, l: &Line, offline: Color) -> Element {
    let idx = l.idx;
    let alert = l.online && l.cpu > 90;
    let (dot_color, cpu, fill) = match l.online {
        true => (if alert { ALERT } else { OK }, format!("{}%", l.cpu), l.cpu as f32 / 100.0),
        false => (offline, "—".to_string(), 0.0),
    };
    let bar = progress(fill).ease(Duration::from_millis(200)).width(160.0);
    let bar = if l.cpu > 90 { bar.accent(ALERT) } else { bar.accent(Role::Accent) };
    button(
        row([
            dot(dot_color, alert),
            text(format!("host-{idx}")).width(110.0).into(),
            text(l.region).color(Role::Muted).width(110.0).into(),
            text(cpu).width(50.0).into(),
            bar.into(),
        ])
        .align(AlignItems::CENTER)
        .gap(12.0)
        .padding_xy(12.0, 0.0),
    )
    .list_item()
    .radius(0.0)
    .height(32.0)
    .on_click(s.with(move |m| {
        m.detail = idx;
        m.drawer_open = true;
    }))
    .into()
}

fn drawer(s: &Store<Model>, m: &Model) -> Element {
    let Some(h) = m.hosts.get(m.detail) else {
        return spacer().into();
    };
    let status = if h.online { "online" } else { "offline" };
    let cpu = if h.online { format!("{}%", h.cpu) } else { "—".into() };
    let bars = h.history.iter().map(|&v| {
        container(spacer())
            .width(8.0)
            .height(v as f32 * 1.2)
            .bg(Role::Accent)
            .into()
    });
    column([
        heading(format!("host-{}", m.detail)).into(),
        text(format!("Region: {}", h.region)).into(),
        text(format!("Status: {status}")).into(),
        text(format!("CPU: {cpu}")).into(),
        row(bars)
            .align(AlignItems::FLEX_END)
            .gap(2.0)
            .height(120.0)
            .into(),
        button(text("Close")).on_click(s.with(|m| m.drawer_open = false)).into(),
    ])
    .gap(12.0)
    .padding(16.0)
    .into()
}

fn hosts_page(s: &Store<Model>, m: &Model) -> Element {
    let loaded = m.hosts.len();
    let online: Vec<&Host> = m.hosts.iter().filter(|h| h.online).collect();
    let avg = match online.len() {
        0 => 0,
        n => online.iter().map(|h| h.cpu).sum::<u32>() / n as u32,
    };
    let alerts = online.iter().filter(|h| h.cpu > 90).count();
    let lines: Vec<Line> = m
        .hosts
        .iter()
        .enumerate()
        .filter(|(i, _)| format!("host-{i}").contains(&m.filter))
        .map(|(idx, h)| Line { idx, region: h.region, cpu: h.cpu, online: h.online })
        .collect();
    let offline = if m.dark { Color::hex(0x5b6372) } else { Color::hex(0x9aa1ad) };
    let sr = s.clone();
    column([
        (loaded < TOTAL)
            .then(|| {
                row([
                    spinner().into(),
                    text(format!("Loading {loaded} / {TOTAL}")).into(),
                    progress(loaded as f32 / TOTAL as f32).grow(1.0).into(),
                ])
                .align(AlignItems::CENTER)
                .gap(12.0)
            })
            .into(),
        row([
            card("Hosts", loaded.to_string()),
            card("Online", online.len().to_string()),
            card("Avg CPU", format!("{avg}%")),
            card("Alerts", alerts.to_string()),
        ])
        .gap(16.0)
        .into(),
        list(Rc::new(lines), move |l: &Line| host_row(&sr, l, offline))
            .animate(false)
            .fill()
            .into(),
        side_panel(drawer(s, m), 360.0).open(m.drawer_open).into(),
    ])
    .gap(16.0)
    .padding(16.0)
    .fill()
    .into()
}

fn settings_page(s: &Store<Model>, m: &Model) -> Element {
    column([
        heading("Settings").into(),
        text("Display name").into(),
        text_input(m.display_name.clone())
            .on_change(s.set(|m, v| m.display_name = v))
            .width(280.0)
            .into(),
        text("Refresh rate").into(),
        row([
            slider(m.refresh, 1.0..=10.0)
                .on_change(s.set(|m, v: f32| m.refresh = v.round()))
                .width(280.0)
                .into(),
            text(format!("{}", m.refresh)).into(),
        ])
        .align(AlignItems::CENTER)
        .gap(12.0)
        .into(),
        row([
            checkbox(m.show_offline).on_change(s.set(|m, v| m.show_offline = v)).into(),
            text("Show offline hosts").into(),
        ])
        .align(AlignItems::CENTER)
        .gap(8.0)
        .into(),
        text("Region").into(),
        dropdown(REGION_OPTIONS, m.region)
            .on_change(s.set(|m, v| m.region = v))
            .into(),
    ])
    .gap(12.0)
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
    .gap(12.0)
    .padding(16.0)
    .fill()
    .into()
}

struct Fleet(Store<Model>);

impl App for Fleet {
    fn view(&self) -> Element {
        let s = self.0.clone();
        self.0
            .view(move |m| {
                let page = match m.nav {
                    Nav::Hosts => hosts_page(&s, m),
                    Nav::Settings => settings_page(&s, m),
                    Nav::About => about_page(),
                };
                column([
                    top_bar(&s, m),
                    row([sidebar(&s, m), page]).fill().into(),
                ])
                .fill()
            })
            .fill()
            .into()
    }
    fn title(&self) -> String {
        "uibench-dfui".into()
    }
    fn size(&self) -> Option<(f32, f32)> {
        Some((1280.0, 800.0))
    }
    fn theme(&self) -> Theme {
        if self.0.lock().dark {
            Theme {
                background: Color::hex(0x15171c),
                surface: Color::hex(0x1f2229),
                ink: Color::hex(0xe6e8ee),
                muted: Color::hex(0x9aa1ad),
                accent: Color::hex(0x5b86ff),
                selected: Color::hex(0x2a3350),
                track: Color::hex(0x343843),
                outline: Color::hex(0x5b6372),
                divider: Color::hex(0x2b2f38),
                ..Theme::default()
            }
        } else {
            Theme {
                background: Color::hex(0xf5f6f8),
                surface: Color::hex(0xffffff),
                ink: Color::hex(0x1d2330),
                muted: Color::hex(0x5b6372),
                accent: Color::hex(0x3b6cf6),
                ..Theme::default()
            }
        }
    }
}

fn main() {
    let start = Instant::now();
    let store = Store::new(Model::default());
    let w = store.clone();
    thread::spawn(move || worker(w));
    if std::env::var_os("UIBENCH").is_some() {
        let b = store.clone();
        thread::spawn(move || bench(b, start));
    }
    dfui::run(Fleet(store));
}
