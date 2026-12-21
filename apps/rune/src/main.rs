#![forbid(unsafe_code)]

mod data;
mod hosts;

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use data::{HOST_COUNT, Host, REGIONS};
use rune::color::hex;
use rune::{App, AppHandle, AppSpec, Color, Cx, El, TextEdit, TextStyle, Tx, col, el, row, text};
use rune_kit::shell::{Sidebar, SidebarRow};
use rune_kit::{Checkbox, Field, Kit, PaletteSeed, Select, SelectAppearance, Slider, Switch, TextInput};

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Hosts,
    Settings,
    About,
}

struct State {
    kit: Kit,
    dark: bool,
    page: Page,
    hosts: Vec<Host>,
    filter: TextEdit,
    selected: Option<usize>,
    paused: Arc<AtomicBool>,
    display_name: TextEdit,
    refresh_rate: f32,
    show_offline: bool,
    region: String,
    region_open: bool,
}

impl State {
    fn new(paused: Arc<AtomicBool>) -> State {
        State {
            kit: kit(false),
            dark: false,
            page: Page::Hosts,
            hosts: Vec::with_capacity(HOST_COUNT),
            filter: TextEdit::default(),
            selected: None,
            paused,
            display_name: TextEdit::new("Operator"),
            refresh_rate: 5.0,
            show_offline: true,
            region: "All".into(),
            region_open: false,
        }
    }

    fn toggle_dark(&mut self) {
        self.dark = !self.dark;
        self.kit = kit(self.dark);
    }

    /// Indices of the hosts passing the filter, in host order.
    fn listed(&self) -> impl Iterator<Item = usize> {
        (0..self.hosts.len()).filter(|&i| self.hosts[i].name.contains(&self.filter.text))
    }
}

fn kit(dark: bool) -> Kit {
    let c = |light: &str, dark_hex: &str| -> Color { hex(if dark { dark_hex } else { light }).expect("valid hex") };
    let mut kit = Kit::from_palette(PaletteSeed {
        bg: c("#f5f6f8", "#15171c"),
        fg: c("#1d2330", "#e6e8ee"),
        accent: c("#3b6cf6", "#5b86ff"),
    });
    kit.c.layer_01 = c("#ffffff", "#1f2229");
    kit.c.text_muted = c("#5b6372", "#9aa1ad");
    kit.c.bg_accent = c("#3b6cf6", "#5b86ff");
    kit.c.success.icon = c("#2fa86b", "#2fa86b");
    kit.c.danger.icon = c("#e5484d", "#e5484d");
    kit.c.knob = Color::WHITE;
    kit.c.knob_on = Color::WHITE;
    kit.c.icon_faint = c("#9aa1ad", "#5b6372");
    kit
}

fn view(s: &State, _: &mut Cx<State>) -> El {
    let k = &s.kit;
    let mut layer = Vec::new();
    let page = match s.page {
        Page::Hosts => hosts::page(s),
        Page::Settings => settings_page(s, &mut layer),
        Page::About => about_page(k),
    };
    let body = col()
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .child(top_bar(s))
        .child(row().w_full().grow(1.0).min_h(0.0).child(sidebar(s)).child(page.grow(1.0).min_w(0.0).h_full()));
    rune_kit::root(body, layer)
}

fn heading(k: &Kit, label: &str) -> El {
    text(label).font(TextStyle::new(20.0, 600.0)).color(k.c.text_base)
}

fn top_bar(s: &State) -> El {
    let k = &s.kit;
    row()
        .w_full()
        .h(56.0)
        .px(16.0)
        .center_y()
        .fill(k.c.layer_01)
        .child(row().grow(1.0).child(heading(k, "Fleet")))
        .child(
            TextInput::new(&s.filter)
                .label("Filter hosts")
                .placeholder("Filter hosts")
                .width(Some(280.0))
                .on_edit(|s: &mut State| &mut s.filter)
                .build(k),
        )
        .child(
            row()
                .grow(1.0)
                .justify_end()
                .child(Switch::new(s.dark).label("Dark").on_toggle(State::toggle_dark).build(k)),
        )
}

fn sidebar(s: &State) -> El {
    let k = &s.kit;
    let items = [("Hosts", Page::Hosts), ("Settings", Page::Settings), ("About", Page::About)];
    let nav = items.into_iter().fold(Sidebar::new().label("Pages").header_padding(0.0, 0.0), |nav, (label, page)| {
        let selected = s.page == page;
        let item = SidebarRow::new(label)
            .height(32.0)
            .selected(selected)
            .on_select(move |s: &mut State, _: &mut Tx| s.page = page)
            .build(k)
            .key(label);
        nav.child(if selected { item.fill(k.c.bg_accent.alpha(0.2)) } else { item })
    });
    el().w(200.0).h_full().pt(8.0).fill(k.c.layer_01).child(nav.build(k))
}

fn settings_page(s: &State, layer: &mut Vec<El>) -> El {
    let k = &s.kit;
    let regions: Vec<&str> = std::iter::once("All").chain(REGIONS).collect();
    let name = TextInput::new(&s.display_name)
        .label("Display name")
        .on_edit(|s: &mut State| &mut s.display_name)
        .build(k);
    let rate = row()
        .gap(12.0)
        .center_y()
        .child(
            Slider::new("refresh-rate", s.refresh_rate)
                .range(1.0..=10.0)
                .step(1.0)
                .label("Refresh rate")
                .hide_label()
                .width(280.0)
                .on_change(|s: &mut State, value, _| s.refresh_rate = value)
                .build(k),
        )
        .child(text(format!("{:.0}", s.refresh_rate)).font(k.ty.ui).color(k.c.text_base));
    let region = Select::new("region", &regions)
        .label("Region")
        .appearance(SelectAppearance::Field)
        .current(Some(&s.region))
        .open(s.region_open)
        .on_toggle(|s: &mut State| s.region_open = !s.region_open)
        .on_close(|s: &mut State| s.region_open = false)
        .on_choose(|s: &mut State, value: &str, _: &mut Tx| {
            s.region = value.into();
            s.region_open = false;
        })
        .build(k, layer);
    col()
        .key("settings")
        .padding(16.0)
        .gap(16.0)
        .items_start()
        .child(heading(k, "Settings"))
        .child(Field::new().label("Display name").control(name).build(k))
        .child(Field::new().label("Refresh rate").control(rate).build(k))
        .child(
            Checkbox::new(s.show_offline)
                .label("Show offline hosts")
                .on_toggle(|s: &mut State| s.show_offline = !s.show_offline)
                .build(k),
        )
        .child(Field::new().label("Region").control(region).build(k))
}

fn about_page(k: &Kit) -> El {
    const PARAGRAPHS: [&str; 2] = [
        "Fleet monitor is a small test app. The same specification is implemented in several Rust UI \
         frameworks to compare code size, effort and runtime cost.",
        "Hosts load in the background, update live and animate. Nothing here talks to a real network: \
         the data comes from a seeded generator.",
    ];
    col()
        .key("about")
        .padding(16.0)
        .gap(12.0)
        .child(heading(k, "About"))
        .children(PARAGRAPHS.map(|p| text(p).font(k.ty.body).color(k.c.text_base).w_full().wrap()))
}

/// Drives the app through the bench phases of the spec, from its own thread.
fn bench(app: &AppHandle<State>, start: Instant) {
    let wait = |t: f64| std::thread::sleep((start + Duration::from_secs_f64(t)).saturating_duration_since(Instant::now()));
    let drawer = |open: bool| {
        app.update(move |s, tx| {
            tx.animated();
            s.selected = if open { s.listed().next() } else { None };
        });
    };

    wait(2.5);
    phase("live", start);

    wait(8.0);
    phase("filter", start);
    for (i, filter) in ["h", "ho", "hos", "host", "host-", "host-7"].into_iter().enumerate() {
        wait(8.0 + 0.2 * i as f64);
        app.update(move |s, _| s.filter = TextEdit::new(filter));
    }

    wait(10.0);
    phase("drawer", start);
    drawer(true);
    wait(12.0);
    drawer(false);
    wait(13.0);
    drawer(true);

    wait(14.0);
    phase("idle", start);
    app.update(|s, tx| {
        tx.animated();
        s.paused.store(true, Ordering::Relaxed);
        s.selected = None;
        s.page = Page::About;
    });

    wait(20.0);
    phase("exit", start);
    app.quit();
}

fn phase(name: &str, start: Instant) {
    println!("UIBENCH {name} {:.3}", start.elapsed().as_secs_f64());
}

fn main() {
    let start = Instant::now();
    let benching = std::env::var_os("UIBENCH").is_some_and(|v| v == "1");
    if benching {
        phase("load", start);
    }

    let app = App::new(AppSpec::without_init("uibench-rune", (1280.0, 800.0), view));
    let handle = app.handle();
    let paused = Arc::new(AtomicBool::new(false));
    let worker_paused = paused.clone();
    let mut started = false;
    app.init(move || State::new(paused))
        .on_ready(move |_| {
            if std::mem::replace(&mut started, true) {
                return;
            }
            let (worker, paused) = (handle.clone(), worker_paused.clone());
            std::thread::spawn(move || data::run(&worker, &paused));
            if benching {
                let app = handle.clone();
                std::thread::spawn(move || bench(&app, start));
            }
        })
        .run();
}
