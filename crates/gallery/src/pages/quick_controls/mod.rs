//! A compact headset panel driven by local sample data.

mod model;

use std::time::Duration;

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Popover, Select, Surface, Text};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use self::model::{Mode, QuickControls, Response, Sample};
use crate::{
    demo::{self, Step},
    scaffold,
};

const REPLY_DELAY: Duration = Duration::from_secs(3);

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page { controls: QuickControls::default() }).into()
}

/// Completes one delayed change, interrupts another, then changes the
/// earbuds' mode with the keyboard.
pub fn demo() -> Vec<Step> {
    let click = |name, fraction| [Step::PressAt(name, fraction), Step::Release, Step::Wait(200)];
    let reply = Step::Wait(REPLY_DELAY.as_millis() as u64 + 250);
    let mut steps = vec![Step::Wait(800)];
    steps.extend(click("response", 0.75));
    steps.extend(click("modes", 0.86));
    steps.extend([Step::Capture("pending"), reply, Step::Capture("confirmed")]);
    steps.extend(click("modes", 0.45));
    steps.extend(click("connection", 0.5));
    steps.extend([reply, Step::Capture("interrupted")]);
    steps.extend(click("connection", 0.5));
    steps.push(Step::Capture("reconnected"));
    steps.extend(click("sample", 0.5));
    steps.extend([
        Step::Capture("device-picker"),
        Step::Key("down"),
        Step::Key("enter"),
        Step::Wait(200),
        Step::Capture("earbuds"),
    ]);
    steps.extend(click("response", 0.25));
    steps.extend(click("modes", 0.55));
    steps.extend([Step::Key("right"), Step::Wait(250), Step::Capture("earbuds-confirmed")]);
    steps.extend(click("sample", 0.5));
    steps.extend([
        Step::Key("end"),
        Step::Key("escape"),
        Step::Wait(200),
        Step::Capture("picker-cancelled"),
        Step::Key("space"),
        Step::Wait(100),
        Step::Key("end"),
        Step::Key("enter"),
        Step::Wait(200),
        Step::Capture("offline-device"),
    ]);
    steps.extend(click("sample", 0.5));
    steps.extend(click("sample-name", 0.5));
    steps.push(Step::Capture("picker-dismissed"));
    steps
}

struct Page {
    controls: QuickControls,
}

impl Page {
    fn request(&mut self, mode: Mode, cx: &mut Context<Self>) {
        if let Some(reply) = self.controls.request(mode) {
            cx.spawn(async move |view, cx| {
                cx.background_executor().timer(REPLY_DELAY).await;
                let _ = view.update(cx, |view, cx| {
                    if view.controls.acknowledge(reply) {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        cx.notify();
    }

    fn mode_status(&self) -> String {
        let controls = &self.controls;
        let confirmed = controls.confirmed().label();
        if let Some(mode) = controls.interrupted {
            format!("No reply for {}. Last confirmed mode: {confirmed}.", mode.label())
        } else if !controls.is_connected(controls.sample) {
            format!("Last confirmed mode: {confirmed}")
        } else if let Some(mode) = controls.pending() {
            format!("Waiting for {}. Confirmed mode: {confirmed}.", mode.label())
        } else {
            format!("Confirmed mode: {confirmed}")
        }
    }

    fn preview(&self, cx: &mut Context<Self>) -> Surface {
        let controls = &self.controls;
        let sample = controls.sample;
        let space = cx.theme().tokens.spacing;
        let connected = controls.is_connected(sample);
        let readings = sample.batteries();
        let has_reading = readings.iter().any(|part| part.level.is_some());
        let battery_title = match (connected, has_reading) {
            (_, false) => "Battery unavailable",
            (false, true) => "Last known battery",
            (true, true) => "Battery",
        };
        let reading_detail = match (sample, connected) {
            (Sample::TravelHeadphones, _) => {
                "This sample has no battery reading. A dash means the charge is unknown."
            }
            (_, false) => "These readings were recorded before the sample disconnected.",
            (Sample::Earbuds, true) => {
                "The left earbud, right earbud and charging case report their charge independently."
            }
            (Sample::Headphones, true) => "The headset reports one battery level in percent.",
        };
        let details = Popover::new(
            "battery-info",
            "Reading details",
            Text::body(reading_detail).id("reading-detail").wrap(),
        );
        let batteries = BatteryRow::new().batteries(readings.iter().map(|part| {
            let battery = Battery::new(part.label).level(part.level).stale(!connected);
            if sample == Sample::Earbuds { battery.label(part.label) } else { battery }
        }));
        let modes = ButtonGroup::new("noise-modes")
            .accessibility_label("Noise mode")
            .segments(
                sample
                    .modes()
                    .iter()
                    .map(|&mode| Segment::new(mode, mode.label()).id(mode.label())),
            )
            .size(ControlSize::Compact)
            .full_width()
            .selected(controls.confirmed())
            .disabled(!connected)
            .on_change(cx.listener(|view, mode, _, cx| view.request(*mode, cx)));
        let status = self.mode_status();
        Surface::floating()
            .flex()
            .flex_col()
            .w(px(352.))
            .max_w_full()
            .min_w_0()
            .gap(px(space.extra_large))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(demo::target(
                        "sample-name",
                        Text::heading(sample.name()).id("sample-name"),
                    ))
                    .child(
                        Text::body(if connected { "Connected" } else { "Disconnected" })
                            .muted()
                            .id("connection-state"),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space.small))
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap(px(space.small))
                            .child(Text::title(battery_title).id("battery-title"))
                            .child(details),
                    )
                    .child(batteries),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(space.extra_small))
                    .child(Text::title("Noise mode").id("mode-title"))
                    .child(demo::target("modes", modes))
                    .child(
                        div()
                            .id("mode-status")
                            .role(Role::Status)
                            .aria_label(status.clone())
                            .flex()
                            .items_center()
                            .gap(px(space.small))
                            .when(controls.pending().is_some(), |row| {
                                row.child(
                                    LoadingIndicator::new(
                                        "pending-indicator",
                                        "Waiting for device",
                                    )
                                    .decorative(true),
                                )
                            })
                            .child(
                                div().min_w_0().flex_1().child(Text::body(status).muted().wrap()),
                            ),
                    ),
            )
    }

    fn simulation(&self, cx: &mut Context<Self>) -> Div {
        let controls = &self.controls;
        let space = cx.theme().tokens.spacing;
        let samples = Select::new("sample-device", "Sample device")
            .options([Sample::Headphones, Sample::Earbuds, Sample::TravelHeadphones].map(
                |sample| {
                    let connection =
                        if controls.is_connected(sample) { "Connected" } else { "Disconnected" };
                    SelectOption::new(sample, sample.name())
                        .description(format!("{} · {connection}", sample.label()))
                },
            ))
            .selected(controls.sample)
            .full_width()
            .on_change(cx.listener(|view, sample, _, cx| {
                view.controls.select_sample(*sample);
                cx.notify();
            }));
        let responses = ButtonGroup::new("reply-time")
            .accessibility_label("Response time")
            .segment(Segment::new(Response::Immediate, "Immediate"))
            .segment(Segment::new(Response::Delayed, format!("{} seconds", REPLY_DELAY.as_secs())))
            .selected(controls.response)
            .size(ControlSize::Compact)
            .segment_width(SegmentWidth::Equal)
            .full_width()
            .on_change(cx.listener(|view, response, _, cx| {
                view.controls.response = *response;
                cx.notify();
            }));
        let connection = Button::new("sample-connection")
            .variant(ButtonVariant::Tonal)
            .size(ControlSize::Compact)
            .label(if controls.is_connected(controls.sample) {
                "Disconnect sample"
            } else {
                "Reconnect sample"
            })
            .on_click(cx.listener(|view, _, _, cx| {
                view.controls.set_connected(!view.controls.is_connected(view.controls.sample));
                cx.notify();
            }));
        div()
            .flex()
            .flex_col()
            .w(px(252.))
            .max_w_full()
            .gap(px(space.medium))
            .py(px(space.small))
            .child(Text::title("Simulation").id("simulation-title"))
            .child(
                SettingRow::new("device-setting", "Sample device", demo::target("sample", samples))
                    .stacked(),
            )
            .child(
                SettingRow::new(
                    "response-setting",
                    "Response time",
                    demo::target("response", responses),
                )
                .stacked(),
            )
            .child(div().flex().child(demo::target("connection", connection)))
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        scaffold::page(
            "Quick controls",
            "Try a sample device, delay its reply, or disconnect it during a mode change.",
            cx,
        )
        .child(
            div()
                .flex()
                .flex_wrap()
                .items_start()
                .gap(cx.theme().space(Space::ExtraLarge))
                .child(self.preview(cx))
                .child(self.simulation(cx)),
        )
    }
}
