//! The hosts page: loading strip, summary cards, virtualized list and detail drawer.

use std::borrow::Cow;
use std::rc::Rc;

use rune::{Beat, Color, Curve, Easing, El, GrowthSpec, ScrollSpec, Sequence, TextStyle, Transition, col, el, row, text};
use rune_kit::{Button, Kit, Progress, ScrollBar, Spinner};

use crate::State;
use crate::data::{HOST_COUNT, Host};

const ROW_HEIGHT: f32 = 32.0;
const BAR_WIDTH: f32 = 160.0;

const PULSE: &[Beat] = &[Beat::new(0.0), Beat::new(0.5).opacity(0.3), Beat::new(1.0)];

pub fn page(s: &State) -> El {
    let mut content = col().w_full().h_full().padding(16.0).gap(16.0);
    if s.hosts.len() < HOST_COUNT {
        content = content.child(loading_strip(s));
    }
    let content = content.child(summary(s)).child(list(s));
    el().key("hosts")
        .clip_soft(0.0)
        .child(content)
        .children(s.selected.map(|i| drawer(&s.kit, &s.hosts[i])))
}

fn loading_strip(s: &State) -> El {
    let k = &s.kit;
    let loaded = s.hosts.len();
    row()
        .key("loading")
        .w_full()
        .gap(12.0)
        .center_y()
        .child(Spinner::new().color(k.c.bg_accent).build(k))
        .child(text(format!("Loading {loaded} / {HOST_COUNT}")).font(k.ty.ui).color(k.c.text_base))
        .child(
            el().grow(1.0).child(
                Progress::new(Some(loaded as f32 / HOST_COUNT as f32)).color(k.c.bg_accent).build(k).w_full(),
            ),
        )
}

fn summary(s: &State) -> El {
    let k = &s.kit;
    let online = s.hosts.iter().filter(|h| h.online).count();
    let total_cpu: u32 = s.hosts.iter().filter(|h| h.online).map(|h| h.cpu).sum();
    let alerts = s.hosts.iter().filter(|h| h.alert()).count();
    let cards = [
        ("Hosts", s.hosts.len().to_string()),
        ("Online", online.to_string()),
        ("Avg CPU", format!("{:.0}%", f64::from(total_cpu) / online.max(1) as f64)),
        ("Alerts", alerts.to_string()),
    ];
    row().key("summary").w_full().gap(16.0).children(cards.map(|(label, value)| {
        col()
            .key(label)
            .grow(1.0)
            .h(88.0)
            .px(16.0)
            .gap(4.0)
            .justify_center()
            .radius(k.radius.lg)
            .fill(k.c.layer_01)
            .child(text(label).font(k.ty.small).color(k.c.text_muted))
            .child(text(value).font(TextStyle::new(28.0, 600.0)).color(k.c.text_base))
    }))
}

fn list(s: &State) -> El {
    let k = &s.kit;
    let listed: Rc<[usize]> = s.listed().collect();
    let keys = listed.clone();
    let rows = col().key("rows").w_full().growth(GrowthSpec::default()).virtual_rows(
        listed.len(),
        ROW_HEIGHT,
        move |s: &State, i| Cow::Borrowed(s.hosts[keys[i]].name.as_str()),
        move |s: &State, i| host_row(&s.kit, listed[i], &s.hosts[listed[i]]),
    );
    col()
        .key("list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .radius(k.radius.lg)
        .fill(k.c.layer_01)
        .scroll(ScrollSpec { stick_bottom: false })
        .child(rows)
        .scroll_bar(k)
}

fn host_row(k: &Kit, index: usize, host: &Host) -> El {
    let cpu = if host.online { format!("{}%", host.cpu) } else { "—".into() };
    row()
        .w_full()
        .h(ROW_HEIGHT)
        .px(16.0)
        .gap(12.0)
        .center_y()
        .role("button")
        .label(host.name.as_str())
        .focusable(true)
        .hover_fill(k.c.hover)
        .on_press(move |s: &mut State| s.selected = Some(index))
        .child(status_dot(k, host))
        .child(text(host.name.as_str()).font(k.ty.ui).color(k.c.text_base).grow(1.0))
        .child(text(host.region).font(k.ty.ui).color(k.c.text_muted).w(100.0))
        .child(text(cpu).font(k.ty.ui).color(k.c.text_base).align(rune::Align::End).w(48.0))
        .child(cpu_bar(k, host))
}

fn status_dot(k: &Kit, host: &Host) -> El {
    let dot = el().key("dot").size(10.0, 10.0).radius(5.0).fill(status_color(k, host));
    if host.alert() { dot.sequence(Sequence::new(PULSE).repeating()) } else { dot }
}

fn status_color(k: &Kit, host: &Host) -> Color {
    match host {
        h if !h.online => k.c.icon_faint,
        h if h.alert() => k.c.danger.icon,
        _ => k.c.success.icon,
    }
}

fn cpu_bar(k: &Kit, host: &Host) -> El {
    let share = if host.online { host.cpu as f32 / 100.0 } else { 0.0 };
    let fill = el()
        .key("fill")
        .w(BAR_WIDTH * share)
        .h(8.0)
        .radius(4.0)
        .fill(if host.alert() { k.c.danger.icon } else { k.c.bg_accent })
        // The colour switches at once; only the width tweens.
        .motion(rune::Spring::NONE)
        .frame_motion(Curve::tween(0.2, Easing::EASE_OUT));
    el().key("bar").w(BAR_WIDTH).h(8.0).radius(4.0).fill(k.c.pressed).animate_layout().child(fill)
}

fn drawer(k: &Kit, host: &Host) -> El {
    let slide = Curve::tween(0.25, Easing::EASE_OUT);
    let status = match host {
        h if !h.online => "Offline",
        h if h.alert() => "Alert",
        _ => "Online",
    };
    let field = |label: &str, value: String| {
        row()
            .key(label)
            .w_full()
            .justify_between()
            .child(text(label).font(k.ty.ui).color(k.c.text_muted))
            .child(text(value).font(k.ty.ui).color(k.c.text_base))
    };
    let history = row().key("history").w_full().h(120.0).gap(3.0).items_end().instant_changes().children(
        host.history.iter().enumerate().map(|(i, &cpu)| {
            el().key(format!("bar-{i}")).grow(1.0).h(120.0 * cpu as f32 / 100.0).fill(k.c.bg_accent)
        }),
    );
    let panel = col()
        .key("drawer")
        .pin(None, Some(0.0), Some(0.0), Some(0.0))
        .w(360.0)
        .padding(16.0)
        .gap(16.0)
        .fill(k.c.layer_01)
        .transition(Transition::move_edge(rune::Edge::Trailing).fade_last(0.01))
        .transition_motion(slide, slide)
        .child(
            row()
                .w_full()
                .justify_between()
                .center_y()
                .child(text(host.name.as_str()).font(TextStyle::new(20.0, 600.0)).color(k.c.text_base))
                .child(Button::new("Close").on_press(|s: &mut State| s.selected = None).build(k)),
        )
        .child(field("Region", host.region.into()))
        .child(field("Status", status.into()))
        .child(field("CPU", if host.online { format!("{}%", host.cpu) } else { "—".into() }))
        .child(text("Last 30 CPU values").font(k.ty.small).color(k.c.text_muted))
        .child(history);
    k.elevate(panel, &k.elevation.floating)
}
