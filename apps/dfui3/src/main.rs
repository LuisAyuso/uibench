use std::collections::VecDeque;
use std::thread;
use std::time::Duration;

use dfui::model::Keyed;
use dfui::taffy::{AlignItems, JustifyContent};
use dfui::widgets::{
    Styled, button, checkbox, column, container, dropdown, heading, list, progress, row,
    side_panel, slider, spacer, spinner, text, text_input, toggle,
};
use dfui::{App, Color, Element, Ink, Instant, Role, Store, Theme};

const TOTAL: usize = 10_000;
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
const REGION_CHOICES: [&str; 6] = ["All", "eu-west", "eu-central", "us-east", "us-west", "ap-south"];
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

#[derive(Clone)]
struct HostRow {
    i: usize,
    name: String,
    region: &'static str,
    cpu: u32,
    online: bool,
}

impl Keyed for HostRow {
    fn key(&self) -> u64 {
        self.i as u64
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Nav {
    Hosts,
    Settings,
    About,
}

struct Model {
    hosts: Vec<Host>,
    nav: Nav,
    query: String,
    dark: bool,
    selected: Option<usize>,
    drawer: bool,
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
            nav: Nav::Hosts,
            query: String::new(),
            dark: false,
            selected: None,
            drawer: false,
            paused: false,
            display_name: "Operator".into(),
            refresh: 5.0,
            show_offline: true,
            region: 0,
        }
    }
}

fn theme(dark: bool) -> Theme {
    let base = Theme::default();
    if dark {
        Theme {
            background: Color::hex(0x15171c),
            surface: Color::hex(0x1f2229),
            ink: Color::hex(0xe6e8ee),
            muted: Color::hex(0x9aa1ad),
            accent: Color::hex(0x5b86ff),
            selected: Color::hex(0x2a3550),
            track: Color::hex(0x343843),
            outline: Color::hex(0x5b6372),
            divider: Color::hex(0x2c3039),
            ..base
        }
    } else {
        Theme {
            background: Color::hex(0xf5f6f8),
            surface: Color::hex(0xffffff),
            ink: Color::hex(0x1d2330),
            muted: Color::hex(0x5b6372),
            accent: Color::hex(0x3b6cf6),
            ..base
        }
    }
}

fn offline(dark: bool) -> Color {
    if dark { Color::hex(0x5b6372) } else { Color::hex(0x9aa1ad) }
}

fn worker(store: Store<Model>) {
    let mut rng = Rng(0x2545F491);
    for b in 0..20 {
        thread::sleep(Duration::from_millis(100));
        let batch: Vec<Host> = (b * 500..(b + 1) * 500)
            .map(|i| {
                let region = REGIONS[(rng.next() % 5) as usize];
                let cpu = rng.next() % 101;
                let online = rng.next() % 10 != 0;
                Host { name: format!("host-{i}"), region, cpu, online, history: [cpu; 30].into() }
            })
            .collect();
        store.update(|m| m.hosts.extend(batch));
    }
    loop {
        thread::sleep(Duration::from_millis(100));
        if store.lock().paused {
            continue;
        }
        let updates: Vec<(usize, u32)> = (0..200)
            .map(|_| ((rng.next() % TOTAL as u32) as usize, rng.next() % 101))
            .collect();
        store.update(|m| {
            for (idx, cpu) in updates {
                let h = &mut m.hosts[idx];
                h.cpu = cpu;
                h.history.pop_front();
                h.history.push_back(cpu);
            }
        });
    }
}

fn bench(store: Store<Model>, start: Instant) {
    let at = |t: f64| {
        let due = start + Duration::from_secs_f64(t);
        if let Some(d) = due.checked_duration_since(Instant::now()) {
            thread::sleep(d);
        }
    };
    let phase = |name: &str| println!("UIBENCH {name} {:.3}", start.elapsed().as_secs_f64());
    phase("load");
    at(2.5);
    phase("live");
    at(8.0);
    phase("filter");
    for (k, q) in ["h", "ho", "hos", "host", "host-", "host-7"].into_iter().enumerate() {
        at(8.0 + 0.2 * k as f64);
        store.update(|m| m.query = q.into());
    }
    let open = |m: &mut Model| {
        m.selected = m.hosts.iter().position(|h| h.name.contains(&m.query));
        m.drawer = m.selected.is_some();
    };
    at(10.0);
    phase("drawer");
    store.update(open);
    at(12.0);
    store.update(|m| m.drawer = false);
    at(13.0);
    store.update(open);
    at(14.0);
    phase("idle");
    store.update(|m| {
        m.paused = true;
        m.drawer = false;
        m.nav = Nav::About;
    });
    at(20.0);
    phase("exit");
    std::process::exit(0);
}

struct Fleet(Store<Model>);

impl App for Fleet {
    fn view(&self) -> Element {
        let s = self.0.clone();
        self.0.view(move |m| shell(&s, m)).into()
    }
    fn theme(&self) -> Theme {
        theme(self.0.lock().dark)
    }
    fn title(&self) -> String {
        "uibench-dfui3".into()
    }
    fn size(&self) -> Option<(f32, f32)> {
        Some((1280.0, 800.0))
    }
}

fn shell(s: &Store<Model>, m: &Model) -> Element {
    let top = row([
        text("Fleet").size(20.0).into(),
        spacer().grow(1.0).into(),
        text_input(m.query.clone())
            .placeholder("Filter hosts")
            .on_change(s.set(|m, v| m.query = v))
            .width(280.0)
            .into(),
        spacer().grow(1.0).into(),
        text("Dark").into(),
        toggle(m.dark).on_change(s.set(|m, v| m.dark = v)).into(),
    ])
    .gap(12.0)
    .padding_xy(16.0, 0.0)
    .align(AlignItems::CENTER)
    .height(56.0)
    .bg(Role::Surface);

    let nav = |label: &str, n: Nav| -> Element {
        let b = button(text(label))
            .list_item()
            .on_click(s.with(move |m| m.nav = n));
        if m.nav == n { b.color(Role::Accent) } else { b }.into()
    };
    let sidebar = column([
        nav("Hosts", Nav::Hosts),
        nav("Settings", Nav::Settings),
        nav("About", Nav::About),
    ])
    .gap(4.0)
    .padding(8.0)
    .width(200.0)
    .bg(Role::Surface);

    let page = match m.nav {
        Nav::Hosts => hosts(s, m),
        Nav::Settings => settings(s, m),
        Nav::About => about(),
    };

    column([
        top.into(),
        row([sidebar.into(), page])
            .fill()
            .align(AlignItems::STRETCH)
            .into(),
    ])
    .fill()
    .into()
}

fn card(label: &str, value: String) -> Element {
    column([
        text(label).size(13.0).color(Role::Muted).into(),
        text(value).size(28.0).into(),
    ])
    .gap(6.0)
    .padding(16.0)
    .justify(JustifyContent::CENTER)
    .height(88.0)
    .fill()
    .bg(Role::Surface)
    .radius(8.0)
    .into()
}

fn dot(color: Color, pulse: bool) -> Element {
    let d = container(spacer()).width(10.0).height(10.0).radius(5.0).bg(color);
    if pulse { d.pulse(Duration::from_secs(1)) } else { d }.into()
}

fn hosts(s: &Store<Model>, m: &Model) -> Element {
    let loaded = m.hosts.len();
    let online: Vec<&Host> = m.hosts.iter().filter(|h| h.online).collect();
    let avg = if online.is_empty() {
        0
    } else {
        online.iter().map(|h| h.cpu as usize).sum::<usize>() / online.len()
    };
    let alerts = online.iter().filter(|h| h.cpu > 90).count();

    let mut children: Vec<Element> = Vec::new();
    if loaded < TOTAL {
        children.push(
            row([
                spinner().into(),
                text(format!("Loading {loaded} / {TOTAL}")).into(),
                progress(loaded as f32 / TOTAL as f32).grow(1.0).into(),
            ])
            .gap(12.0)
            .align(AlignItems::CENTER)
            .into(),
        );
    }
    children.push(
        row([
            card("Hosts", loaded.to_string()),
            card("Online", online.len().to_string()),
            card("Avg CPU", format!("{avg}%")),
            card("Alerts", alerts.to_string()),
        ])
        .gap(16.0)
        .into(),
    );

    let rows: Vec<HostRow> = m
        .hosts
        .iter()
        .enumerate()
        .filter(|(_, h)| h.name.contains(&m.query))
        .map(|(i, h)| HostRow { i, name: h.name.clone(), region: h.region, cpu: h.cpu, online: h.online })
        .collect();
    let off = offline(m.dark);
    let st = s.clone();
    children.push(
        list(rows, move |h: &HostRow| {
            let i = h.i;
            let alert = h.online && h.cpu > 90;
            let (color, cpu, fill) = if h.online {
                (OK, format!("{}%", h.cpu), h.cpu as f32 / 100.0)
            } else {
                (off, "—".to_string(), 0.0)
            };
            let ink: Ink = if alert { ALERT.into() } else { Role::Accent.into() };
            let bar = progress(fill).accent(ink).ease(Duration::from_millis(200)).width(160.0);
            button(
                row([
                    dot(if alert { ALERT } else { color }, alert),
                    text(h.name.clone()).width(120.0).into(),
                    text(h.region).color(Role::Muted).width(110.0).into(),
                    text(cpu).width(50.0).into(),
                    bar.into(),
                ])
                .gap(12.0)
                .align(AlignItems::CENTER)
                .padding_xy(12.0, 0.0),
            )
            .list_item()
            .radius(0.0)
            .height(32.0)
            .on_click(st.with(move |m| {
                m.selected = Some(i);
                m.drawer = true;
            }))
        })
        .fill()
        .into(),
    );

    if let Some(h) = m.selected.and_then(|i| m.hosts.get(i)) {
        children.push(drawer(s, h, m.drawer));
    }

    column(children).gap(16.0).padding(16.0).fill().into()
}

fn drawer(s: &Store<Model>, h: &Host, open: bool) -> Element {
    let status = if h.online { "online" } else { "offline" };
    let cpu = if h.online { format!("{}%", h.cpu) } else { "—".into() };
    let bars = row(h.history.iter().map(|&v| {
        container(spacer())
            .width(8.0)
            .height(v as f32 * 1.2)
            .bg(Role::Accent)
            .into()
    }))
    .gap(2.0)
    .align(AlignItems::END)
    .height(120.0);
    side_panel(
        column([
            heading(h.name.clone()).into(),
            text(format!("Region: {}", h.region)).into(),
            text(format!("Status: {status}")).into(),
            text(format!("CPU: {cpu}")).into(),
            text("Last 30 CPU values").color(Role::Muted).into(),
            bars.into(),
            button(text("Close")).on_click(s.with(|m| m.drawer = false)).into(),
        ])
        .gap(12.0)
        .padding(16.0),
        360.0,
    )
    .open(open)
    .into()
}

fn settings(s: &Store<Model>, m: &Model) -> Element {
    let field = |label: &str, e: Element| -> Element {
        row([text(label).width(160.0).into(), e])
            .gap(12.0)
            .align(AlignItems::CENTER)
            .into()
    };
    column([
        heading("Settings").into(),
        field(
            "Display name",
            text_input(m.display_name.clone())
                .on_change(s.set(|m, v| m.display_name = v))
                .width(280.0)
                .into(),
        ),
        field(
            "Refresh rate",
            row([
                slider(m.refresh, 1.0..=10.0)
                    .on_change(s.set(|m, v: f32| m.refresh = v.round()))
                    .width(240.0)
                    .into(),
                text(format!("{}", m.refresh)).into(),
            ])
            .gap(12.0)
            .align(AlignItems::CENTER)
            .into(),
        ),
        field(
            "Show offline hosts",
            checkbox(m.show_offline).on_change(s.set(|m, v| m.show_offline = v)).into(),
        ),
        field(
            "Region",
            dropdown(REGION_CHOICES, m.region).on_change(s.set(|m, v| m.region = v)).into(),
        ),
    ])
    .gap(16.0)
    .padding(16.0)
    .fill()
    .into()
}

fn about() -> Element {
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
