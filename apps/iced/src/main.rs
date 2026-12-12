use std::collections::VecDeque;
use std::f32::consts::PI;
use std::time::{Duration, Instant};

use iced::animation::{Animation, Easing};
use iced::futures::channel::mpsc;
use iced::futures::{SinkExt, Stream};
use iced::widget::canvas::{Frame, Geometry, Path, Stroke, path::Arc};
use iced::widget::{
    button, canvas, checkbox, column, container, float, opaque, pick_list, progress_bar, right, row,
    scrollable, slider, space, stack, text, text_input, toggler,
};
use iced::{
    Border, Bottom, Center, Color, Element, Fill, Rectangle, Renderer, Subscription, Task, Theme,
    Vector, color, mouse, stream, theme, window,
};

const TOTAL: usize = 10_000;
const REGIONS: [&str; 5] = ["eu-west", "eu-central", "us-east", "us-west", "ap-south"];
const REGION_CHOICES: [&str; 6] = ["All", "eu-west", "eu-central", "us-east", "us-west", "ap-south"];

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

#[derive(Debug, Clone)]
struct Host {
    name: String,
    region: &'static str,
    cpu: u8,
    online: bool,
    history: VecDeque<u8>,
    bar: Animation<f32>,
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Page {
    Hosts,
    Settings,
    About,
}

#[derive(Debug, Clone)]
enum Message {
    Loaded(Vec<Host>),
    Updated(Vec<(usize, u8)>),
    Tick(Instant),
    Filter(String),
    Dark(bool),
    Nav(Page),
    Open(usize),
    OpenFirst,
    Close,
    DisplayName(String),
    Refresh(u8),
    ShowOffline(bool),
    Region(&'static str),
    Pause,
    Phase(&'static str),
    Script(Vec<Message>),
}

#[derive(Clone, Copy)]
struct Colors {
    surface: Color,
    text: Color,
    muted: Color,
    accent: Color,
    ok: Color,
    alert: Color,
    offline: Color,
}

impl Colors {
    fn new(dark: bool) -> Self {
        if dark {
            Colors {
                surface: color!(0x1f2229),
                text: color!(0xe6e8ee),
                muted: color!(0x9aa1ad),
                accent: color!(0x5b86ff),
                ok: color!(0x2fa86b),
                alert: color!(0xe5484d),
                offline: color!(0x5b6372),
            }
        } else {
            Colors {
                surface: color!(0xffffff),
                text: color!(0x1d2330),
                muted: color!(0x5b6372),
                accent: color!(0x3b6cf6),
                ok: color!(0x2fa86b),
                alert: color!(0xe5484d),
                offline: color!(0x9aa1ad),
            }
        }
    }
}

fn make_theme(dark: bool) -> Theme {
    let c = Colors::new(dark);
    let base = if dark { theme::Palette::DARK } else { theme::Palette::LIGHT };
    Theme::custom(
        if dark { "Fleet Dark" } else { "Fleet Light" },
        theme::Palette {
            background: if dark { color!(0x15171c) } else { color!(0xf5f6f8) },
            text: c.text,
            primary: c.accent,
            success: c.ok,
            danger: c.alert,
            ..base
        },
    )
}

struct App {
    start: Instant,
    now: Instant,
    hosts: Vec<Host>,
    filter: String,
    dark: bool,
    theme: Theme,
    page: Page,
    selected: Option<usize>,
    drawer: Animation<bool>,
    paused: bool,
    display_name: String,
    refresh: u8,
    show_offline: bool,
    region: &'static str,
}

impl App {
    fn new(start: Instant) -> (Self, Task<Message>) {
        let app = App {
            start,
            now: Instant::now(),
            hosts: Vec::with_capacity(TOTAL),
            filter: String::new(),
            dark: false,
            theme: make_theme(false),
            page: Page::Hosts,
            selected: None,
            drawer: Animation::new(false)
                .duration(Duration::from_millis(250))
                .easing(Easing::EaseOut),
            paused: false,
            display_name: "Operator".into(),
            refresh: 5,
            show_offline: true,
            region: "All",
        };
        let task = if std::env::var_os("UIBENCH").is_some() {
            app.phase("load");
            bench_script(start)
        } else {
            Task::none()
        };
        (app, task)
    }

    fn phase(&self, name: &str) {
        println!("UIBENCH {name} {:.3}", self.start.elapsed().as_secs_f64());
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Loaded(batch) => self.hosts.extend(batch),
            Message::Updated(changes) => {
                let now = Instant::now();
                for (idx, cpu) in changes {
                    let h = &mut self.hosts[idx];
                    h.cpu = cpu;
                    h.history.pop_front();
                    h.history.push_back(cpu);
                    h.bar.go_mut(cpu as f32, now);
                }
            }
            Message::Tick(now) => self.now = now,
            Message::Filter(f) => self.filter = f,
            Message::Dark(d) => {
                self.dark = d;
                self.theme = make_theme(d);
            }
            Message::Nav(p) => self.page = p,
            Message::Open(i) => {
                self.selected = Some(i);
                self.drawer.go_mut(true, Instant::now());
            }
            Message::OpenFirst => {
                if let Some(i) = self.hosts.iter().position(|h| h.name.contains(&self.filter)) {
                    return self.update(Message::Open(i));
                }
            }
            Message::Close => self.drawer.go_mut(false, Instant::now()),
            Message::DisplayName(s) => self.display_name = s,
            Message::Refresh(r) => self.refresh = r,
            Message::ShowOffline(b) => self.show_offline = b,
            Message::Region(r) => self.region = r,
            Message::Pause => self.paused = true,
            Message::Phase(name) => {
                self.phase(name);
                if name == "exit" {
                    return iced::exit();
                }
            }
            Message::Script(messages) => {
                return Task::batch(messages.into_iter().map(|m| self.update(m)));
            }
        }
        Task::none()
    }

    fn loading(&self) -> bool {
        self.hosts.len() < TOTAL
    }

    fn subscription(&self) -> Subscription<Message> {
        let now = Instant::now();
        let hosts_animating = self.page == Page::Hosts
            && self.hosts.iter().any(|h| {
                h.bar.is_animating(now)
                    || (h.online && h.cpu > 90 && h.name.contains(&self.filter))
            });
        let animating = self.loading() || self.drawer.is_animating(now) || hosts_animating;

        Subscription::batch([
            if self.paused { Subscription::none() } else { Subscription::run(worker) },
            if animating { window::frames().map(Message::Tick) } else { Subscription::none() },
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        let c = Colors::new(self.dark);
        let surface = move |_: &Theme| container::background(c.surface);

        let top = container(
            row![
                text("Fleet").size(22),
                space::horizontal(),
                text_input("Filter hosts", &self.filter).on_input(Message::Filter).width(280),
                space::horizontal(),
                toggler(self.dark).label("Dark").on_toggle(Message::Dark),
            ]
            .align_y(Center),
        )
        .padding([0, 16])
        .center_y(56)
        .style(surface);

        let nav = |label: &'static str, page: Page| {
            button(text(label))
                .width(Fill)
                .on_press(Message::Nav(page))
                .style(if self.page == page { button::primary } else { button::text })
        };
        let sidebar = container(
            column![
                nav("Hosts", Page::Hosts),
                nav("Settings", Page::Settings),
                nav("About", Page::About)
            ]
            .spacing(4),
        )
        .padding(8)
        .width(200)
        .height(Fill)
        .style(surface);

        let page = match self.page {
            Page::Hosts => self.hosts_page(c),
            Page::Settings => self.settings_page(),
            Page::About => self.about_page(),
        };

        column![top, row![sidebar, page]].into()
    }

    fn hosts_page(&self, c: Colors) -> Element<'_, Message> {
        let mut content = column![].spacing(16).padding(16);

        if self.loading() {
            let angle = self.now.duration_since(self.start).as_secs_f32() * 2.0 * PI;
            content = content.push(
                row![
                    canvas(Spinner { angle, color: c.accent }).width(20).height(20),
                    text!("Loading {} / {TOTAL}", self.hosts.len()),
                    progress_bar(0.0..=TOTAL as f32, self.hosts.len() as f32).girth(8),
                ]
                .spacing(12)
                .align_y(Center),
            );
        }

        let online: Vec<&Host> = self.hosts.iter().filter(|h| h.online).collect();
        let avg = if online.is_empty() {
            0
        } else {
            online.iter().map(|h| h.cpu as u32).sum::<u32>() / online.len() as u32
        };
        let alerts = online.iter().filter(|h| h.cpu > 90).count();
        let card = |label: &'static str, value: String| {
            container(column![text(label).size(13).color(c.muted), text(value).size(28)].spacing(6))
                .padding(14)
                .width(Fill)
                .height(88)
                .style(move |_| {
                    container::background(c.surface).border(Border::default().rounded(8))
                })
        };
        content = content.push(
            row![
                card("Hosts", self.hosts.len().to_string()),
                card("Online", online.len().to_string()),
                card("Avg CPU", format!("{avg}%")),
                card("Alerts", alerts.to_string()),
            ]
            .spacing(16),
        );

        let t = self.now.duration_since(self.start).as_secs_f32();
        let pulse = 0.65 + 0.35 * (t * 2.0 * PI).cos();
        let rows = self
            .hosts
            .iter()
            .enumerate()
            .filter(|(_, h)| h.name.contains(&self.filter))
            .map(|(i, h)| host_row(i, h, c, pulse, self.now));
        content = content.push(scrollable(column(rows).spacing(2)).height(Fill));

        let mut layers = stack![content];
        if let Some(i) = self.selected
            && (self.drawer.value() || self.drawer.is_animating(self.now))
        {
            let offset = self.drawer.interpolate(360.0, 0.0, self.now);
            layers = layers.push(right(
                float(opaque(drawer(&self.hosts[i], c)))
                    .translate(move |_, _| Vector::new(offset, 0.0)),
            ));
        }
        layers.into()
    }

    fn settings_page(&self) -> Element<'_, Message> {
        column![
            text("Settings").size(24),
            column![
                text("Display name"),
                text_input("", &self.display_name).on_input(Message::DisplayName).width(320),
            ]
            .spacing(6),
            row![
                text("Refresh rate"),
                slider(1..=10, self.refresh, Message::Refresh).width(240),
                text(self.refresh),
            ]
            .spacing(12)
            .align_y(Center),
            checkbox(self.show_offline)
                .label("Show offline hosts")
                .on_toggle(Message::ShowOffline),
            row![
                text("Region"),
                pick_list(&REGION_CHOICES[..], Some(self.region), Message::Region),
            ]
            .spacing(12)
            .align_y(Center),
        ]
        .spacing(20)
        .padding(16)
        .into()
    }

    fn about_page(&self) -> Element<'_, Message> {
        column![
            text("About").size(24),
            text(
                "Fleet monitor is a small test app. The same specification is implemented in \
                 several Rust UI frameworks to compare code size, effort and runtime cost."
            ),
            text(
                "Hosts load in the background, update live and animate. Nothing here talks to \
                 a real network: the data comes from a seeded generator."
            ),
        ]
        .spacing(12)
        .padding(16)
        .into()
    }
}

fn host_row(i: usize, h: &Host, c: Colors, pulse: f32, now: Instant) -> Element<'_, Message> {
    let alert = h.online && h.cpu > 90;
    let dot = match (h.online, alert) {
        (false, _) => c.offline,
        (true, true) => c.alert.scale_alpha(pulse),
        (true, false) => c.ok,
    };
    let (cpu, fill) = if h.online {
        (format!("{}%", h.cpu), h.bar.interpolate_with(|v| v, now))
    } else {
        ("—".to_string(), 0.0)
    };
    let bar_color = if alert { c.alert } else { c.accent };

    button(
        row![
            container(space()).width(10).height(10).style(move |_| {
                container::background(dot).border(Border::default().rounded(5))
            }),
            text(&h.name).width(110),
            text(h.region).width(100).color(c.muted),
            text(cpu).width(50),
            progress_bar(0.0..=100.0, fill).length(160).girth(8).style(move |t: &Theme| {
                progress_bar::Style {
                    background: t.palette().background.into(),
                    bar: bar_color.into(),
                    border: Border::default().rounded(4),
                }
            }),
        ]
        .spacing(12)
        .align_y(Center),
    )
    .on_press(Message::Open(i))
    .width(Fill)
    .height(32)
    .padding([0, 12])
    .style(move |_, status| button::Style {
        background: Some(
            match status {
                button::Status::Hovered | button::Status::Pressed => c.accent.scale_alpha(0.08),
                _ => c.surface,
            }
            .into(),
        ),
        text_color: c.text,
        border: Border::default().rounded(4),
        ..button::Style::default()
    })
    .into()
}

fn drawer(h: &Host, c: Colors) -> Element<'_, Message> {
    let bars = row(h.history.iter().map(|&v| {
        container(space())
            .width(8)
            .height(v as f32 * 1.2)
            .style(move |_| container::background(c.accent))
            .into()
    }))
    .spacing(3)
    .height(120)
    .align_y(Bottom);

    let (status, cpu) = if h.online {
        ("online", format!("{}%", h.cpu))
    } else {
        ("offline", "—".to_string())
    };

    container(
        column![
            row![
                text(&h.name).size(22),
                space::horizontal(),
                button("Close").on_press(Message::Close)
            ]
            .align_y(Center),
            text!("Region: {}", h.region).color(c.muted),
            text!("Status: {status}"),
            text!("CPU: {cpu}"),
            text("Last 30 CPU values").color(c.muted),
            bars,
        ]
        .spacing(12),
    )
    .padding(16)
    .width(360)
    .height(Fill)
    .style(move |_| {
        container::background(c.surface).shadow(iced::Shadow {
            color: Color::BLACK.scale_alpha(0.2),
            offset: Vector::ZERO,
            blur_radius: 16.0,
        })
    })
    .into()
}

struct Spinner {
    angle: f32,
    color: Color,
}

impl<Message> canvas::Program<Message> for Spinner {
    type State = ();

    fn draw(
        &self,
        _state: &(),
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        let mut frame = Frame::new(renderer, bounds.size());
        let arc = Path::new(|p| {
            p.arc(Arc {
                center: frame.center(),
                radius: bounds.width / 2.0 - 2.0,
                start_angle: self.angle.into(),
                end_angle: (self.angle + 1.5 * PI).into(),
            })
        });
        frame.stroke(&arc, Stroke::default().with_color(self.color).with_width(3.0));
        vec![frame.into_geometry()]
    }
}

fn worker() -> impl Stream<Item = Message> {
    stream::channel(100, async |mut output: mpsc::Sender<Message>| {
        let mut rng = Rng(0x2545F491);
        for batch in 0..TOTAL / 500 {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let hosts = (batch * 500..(batch + 1) * 500)
                .map(|i| {
                    let region = REGIONS[(rng.next() % 5) as usize];
                    let cpu = (rng.next() % 101) as u8;
                    let online = rng.next() % 10 != 0;
                    Host {
                        name: format!("host-{i}"),
                        region,
                        cpu,
                        online,
                        history: VecDeque::from(vec![cpu; 30]),
                        bar: Animation::new(cpu as f32)
                            .duration(Duration::from_millis(200))
                            .easing(Easing::EaseOut),
                    }
                })
                .collect();
            let _ = output.send(Message::Loaded(hosts)).await;
        }
        loop {
            tokio::time::sleep(Duration::from_millis(100)).await;
            let changes = (0..200)
                .map(|_| ((rng.next() % TOTAL as u32) as usize, (rng.next() % 101) as u8))
                .collect();
            let _ = output.send(Message::Updated(changes)).await;
        }
    })
}

fn bench_script(start: Instant) -> Task<Message> {
    use Message::*;
    let at = |secs: f64, messages: Vec<Message>| {
        let when = start + Duration::from_secs_f64(secs);
        Task::perform(tokio::time::sleep_until(when.into()), move |_| {
            Script(messages.clone())
        })
    };
    let mut tasks = vec![
        at(2.5, vec![Phase("live")]),
        at(8.0, vec![Phase("filter"), Filter("h".into())]),
    ];
    for (k, f) in ["ho", "hos", "host", "host-", "host-7"].into_iter().enumerate() {
        tasks.push(at(8.2 + 0.2 * k as f64, vec![Filter(f.into())]));
    }
    tasks.extend([
        at(10.0, vec![Phase("drawer"), OpenFirst]),
        at(12.0, vec![Close]),
        at(13.0, vec![OpenFirst]),
        at(14.0, vec![Phase("idle"), Pause, Close, Nav(Page::About)]),
        at(20.0, vec![Phase("exit")]),
    ]);
    Task::batch(tasks)
}

fn main() -> iced::Result {
    let start = Instant::now();
    iced::application(move || App::new(start), App::update, App::view)
        .title("uibench-iced")
        .theme(|app: &App| app.theme.clone())
        .subscription(App::subscription)
        .window_size((1280.0, 800.0))
        .run()
}
