//! The Battery page: levels, states, resolutions and rows in a popover.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page { level: 82.0, charging: false, stale: false, unknown: false }).into()
}

/// Drains the live readouts from full to empty through the slider, then
/// turns on charging, staleness and an unknown level in turn.
pub fn demo() -> Vec<Step> {
    let hold = Step::Wait(1000);
    let frame = Step::Wait(40);
    let drain = |from: i32, to: i32| {
        (0..=(from - to) / 4).flat_map(move |index| {
            [Step::DragTo("level", (from - index * 4) as f32 / 100.0), frame]
        })
    };
    let toggle = |name| [Step::Press(name), Step::Release];
    let mut steps = vec![Step::Wait(900), Step::PressAt("level", 0.98), frame];
    steps.extend(drain(98, 54));
    steps.extend([Step::Wait(120), Step::Capture("draining")]);
    steps.extend(drain(54, 14));
    steps.extend([hold, Step::Capture("low")]);
    steps.extend(drain(14, 2));
    steps.extend([hold, Step::Capture("empty")]);
    steps.extend(drain(2, 2).chain([
        Step::DragTo("level", 0.3),
        frame,
        Step::DragTo("level", 0.64),
    ]));
    steps.extend([Step::Release, Step::Wait(70), Step::Capture("refilling"), hold]);
    steps.extend(toggle("charging"));
    steps.extend([hold, Step::Capture("charging")]);
    steps.extend(toggle("stale"));
    steps.extend([hold, Step::Capture("stale")]);
    steps.extend(toggle("unknown"));
    steps.extend([Step::Leave, hold, Step::Capture("unknown")]);
    steps
}

struct Page {
    /// The level of the live readouts, set by the slider.
    level: f32,
    charging: bool,
    stale: bool,
    /// Whether the case of the live row reports no level.
    unknown: bool,
}

impl Page {
    fn levels(&self, cx: &mut Context<Self>) -> Surface {
        let readout = |caption, level: Option<u8>, cx: &App| {
            scaffold::sample(caption, Battery::new(caption).level(level), cx)
        };
        scaffold::section("Levels", cx).child(
            Self::row(cx)
                .child(readout("Full", Some(100), cx))
                .child(readout("Reported", Some(82), cx))
                .child(readout("Half", Some(45), cx))
                .child(readout("Low from 20", Some(20), cx))
                .child(readout("Low", Some(5), cx))
                .child(readout("Empty", Some(0), cx))
                .child(readout("Unknown", None, cx)),
        )
    }

    fn states(&self, cx: &mut Context<Self>) -> Surface {
        let sample = |caption, battery: Battery, cx: &App| scaffold::sample(caption, battery, cx);
        scaffold::section("States and resolution", cx).child(
            Self::row(cx)
                .child(sample("Charging", Battery::new("charging").level(64).charging(true), cx))
                .child(sample(
                    "Low, charging",
                    Battery::new("low-charging").level(12).charging(true),
                    cx,
                ))
                .child(sample("Kept from earlier", Battery::new("stale").level(64).stale(true), cx))
                .child(sample(
                    "Kept, low",
                    Battery::new("stale-low").level(12).stale(true).charging(true),
                    cx,
                ))
                .child(sample("87 in percent", Battery::new("percent").level(87), cx))
                .child(sample(
                    "87 in tens",
                    Battery::new("tens").level(87).resolution(BatteryResolution::Tens),
                    cx,
                ))
                .child(sample(
                    "A bucket at 75",
                    Battery::new("coarse").level(75).resolution(BatteryResolution::Coarse),
                    cx,
                )),
        )
    }

    fn row(cx: &App) -> Div {
        div().flex().items_start().gap(cx.theme().space(Space::Large))
    }

    /// The readouts the slider and the switches drive. A Korean row names
    /// and describes its readouts in Korean as well.
    fn trio(&self, id: &'static str, labels: [&'static str; 3], korean: bool) -> BatteryRow {
        let level = self.level.round() as u8;
        let [left, right, case] = labels;
        let battery = |part: &'static str, label: &'static str, level: Option<u8>| {
            let battery = Battery::new((ElementId::from(id), part))
                .label(label)
                .level(level)
                .stale(self.stale);
            if korean {
                battery.accessibility_label(format!("{label} 배터리")).describe(in_korean)
            } else {
                battery
            }
        };
        BatteryRow::new()
            .battery(battery("left", left, Some(level)).charging(self.charging))
            .battery(battery("right", right, Some(level.saturating_sub(6))).charging(self.charging))
            .battery(battery("case", case, (!self.unknown).then_some(45)).charging(true))
    }

    fn live(&self, cx: &mut Context<Self>) -> Surface {
        let switch =
            |name: &'static str, on: bool, set: fn(&mut Page, bool), cx: &mut Context<Self>| {
                demo::target(
                    name,
                    Switch::new(name).label(name_of(name)).checked(on).full_width().on_change(
                        cx.listener(move |page, on: &bool, _, cx| {
                            set(page, *on);
                            cx.notify();
                        }),
                    ),
                )
            };
        scaffold::section("Live", cx)
            .child(self.trio("live", ["Left", "Right", "Case"], false))
            .child(demo::target(
                "level",
                Slider::new("level")
                    .accessibility_label("Level of the earbuds, percent")
                    .step(1.0)
                    .value(self.level)
                    .on_change(cx.listener(|page, level: &f32, _, cx| {
                        page.level = *level;
                        cx.notify();
                    })),
            ))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(switch("charging", self.charging, |page, on| page.charging = on, cx))
                    .child(switch("stale", self.stale, |page, on| page.stale = on, cx))
                    .child(switch("unknown", self.unknown, |page, on| page.unknown = on, cx)),
            )
    }

    fn popover(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let level = self.level.round() as u8;
        Surface::floating()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(312.))
            .gap(theme.space(Space::Medium))
            .child(
                div()
                    .flex()
                    .items_end()
                    .justify_between()
                    .gap(theme.space(Space::Medium))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .min_w_0()
                            .child(Text::title("Headset 01").truncate())
                            .child(Text::label("Connected · 연결됨").muted()),
                    )
                    .child(
                        Battery::new("single")
                            .level(level)
                            .charging(self.charging)
                            .stale(self.stale)
                            .accessibility_label("배터리")
                            .describe(in_korean),
                    ),
            )
            .child(self.trio("english", ["Left", "Right", "Case"], false))
            .child(self.trio("korean", ["왼쪽", "오른쪽", "케이스"], true))
    }
}

/// A reading in Korean words, for assistive technology.
fn in_korean(reading: &BatteryReading) -> String {
    let mut words = match reading.level {
        None => "잔량을 알 수 없음".to_owned(),
        Some(level) if reading.approximate => format!("약 {level}퍼센트"),
        Some(level) => format!("{level}퍼센트"),
    };
    for (applies, word) in [
        (reading.low, ", 부족"),
        (reading.charging, ", 충전 중"),
        (reading.stale, ", 마지막으로 확인한 잔량"),
    ] {
        if applies {
            words.push_str(word);
        }
    }
    words
}

/// The label of a live switch, by its demo target name.
fn name_of(switch: &str) -> &'static str {
    match switch {
        "charging" => "Charging",
        "stale" => "Kept from earlier",
        _ => "Case not reporting",
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        scaffold::page(
            "Battery",
            "The charge of a device or of each of its parts. The number is exact at once; the bar follows it.",
            cx,
        )
        .child(self.levels(cx))
        .child(self.states(cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::Medium))
                .child(self.live(cx).flex_1().min_w_0())
                .child(self.popover(cx)),
        )
    }
}
