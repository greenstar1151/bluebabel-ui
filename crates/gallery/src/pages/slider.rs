//! The Slider page: ranges, steps, value labels and a compact popover.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page {
        values: [35.0, 8.0, 1.5, 2.0, 12.0, 6.0, 14.0],
        committed: [35.0, 8.0, 1.5, 2.0, 12.0, 6.0, 14.0],
    })
    .into()
}

/// Hover, press, a sweep along the track and back, the release that commits
/// it, and the keyboard: the focus outline in the middle and at both ends.
pub fn demo() -> Vec<Step> {
    let hold = Step::Wait(1000);
    let frame = Step::Wait(40);
    let sweep = |from: i32, to: i32| {
        let direction = if to > from { 1 } else { -1 };
        let count = (to - from).abs() / 5;
        (0..=count).flat_map(move |index| {
            let fraction = (from + direction * index * 5) as f32 / 100.0;
            [Step::DragTo("level", fraction), frame]
        })
    };
    let mut steps = vec![
        Step::Wait(900),
        Step::Hover("level"),
        hold,
        Step::Capture("hover"),
        Step::PressAt("level", 0.3),
        hold,
        Step::Capture("pressed"),
    ];
    steps.extend(sweep(30, 90));
    steps.push(Step::Capture("dragging"));
    steps.extend(sweep(90, 15));
    steps.extend(sweep(15, 60));
    steps.extend([
        hold,
        Step::Capture("dragged"),
        Step::Release,
        Step::Leave,
        hold,
        Step::Capture("released"),
        // The press left focus on the slider. One stop back and forward
        // again returns to it with the keyboard.
        Step::Key("shift-tab"),
        Step::Key("tab"),
        Step::Key("right"),
        hold,
        Step::Capture("focus"),
        Step::Key("home"),
        hold,
        Step::Capture("focus-start"),
        Step::Key("end"),
        hold,
        Step::Capture("focus-end"),
        Step::Key("pagedown"),
        Step::Key("pagedown"),
        Step::Key("left"),
        hold,
        Step::Capture("keys"),
    ]);
    steps
}

struct Page {
    /// The value of every slider on the page, by position.
    values: [f32; 7],
    /// The value each slider last committed.
    committed: [f32; 7],
}

/// A gain with its sign and unit, at half-decibel precision.
fn decibels(gain: f32) -> String {
    // A value that rounds to zero carries no sign.
    if gain.abs() < 0.05 { "0 dB".into() } else { format!("{gain:+.1} dB") }
}

impl Page {
    /// A slider that shows and changes the value at `index`.
    fn slider(&self, index: usize, name: &'static str, cx: &mut Context<Self>) -> Slider {
        Slider::new(("slider", index))
            .accessibility_label(name)
            .value(self.values[index])
            .on_change(cx.listener(move |page, value: &f32, _, cx| {
                page.values[index] = *value;
                cx.notify();
            }))
            .on_commit(cx.listener(move |page, value: &f32, _, cx| {
                page.committed[index] = *value;
                cx.notify();
            }))
    }

    /// A sample that spans its section, so that the slider has a width to
    /// fill, with a caption under it.
    fn sample(caption: impl Into<SharedString>, slider: impl IntoElement, cx: &App) -> Div {
        div()
            .flex()
            .flex_col()
            .gap(cx.theme().space(Space::ExtraSmall))
            .child(slider)
            .child(Text::label(caption).muted().wrap())
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        scaffold::page(
            "Slider",
            "A value chosen along a range. The handle stands at the value without easing; hover, press and focus are what move.",
            cx,
        )
        .child(self.ranges(cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::Medium))
                .child(self.steps(cx).flex_1().min_w_0())
                .child(self.popover(cx)),
        )
    }
}

impl Page {
    fn ranges(&self, cx: &mut Context<Self>) -> Surface {
        // One label width for the column, so that the tracks end together.
        let label = px(40.);
        scaffold::section("Ranges", cx)
            .child(Self::sample(
                format!(
                    "Every position from 0 to 100. Shown {:.0}, committed {:.0}: the commit follows the release.",
                    self.values[0], self.committed[0],
                ),
                self.slider(0, "Volume, percent", cx)
                    .value_label(|value| format!("{value:.0}%"))
                    .value_label_width(label),
                cx,
            ))
            .child(Self::sample(
                format!(
                    "Steps of 1 from 0 to 20, with stops. Shown {:.0}, committed {:.0}.",
                    self.values[1], self.committed[1],
                ),
                demo::target(
                    "level",
                    self.slider(1, "Ambient sound level", cx)
                        .range(0.0..=20.0)
                        .step(1.0)
                        .stops()
                        .value_label(|value| format!("{value:.0}"))
                        .value_label_width(label),
                ),
                cx,
            ))
            .child(Self::sample(
                "Disabled",
                Slider::new("disabled")
                    .accessibility_label("Ambient sound level")
                    .range(0.0..=20.0)
                    .step(1.0)
                    .stops()
                    .value(12.0)
                    .value_label(|value| format!("{value:.0}"))
                    .value_label_width(label)
                    .disabled(true),
                cx,
            ))
    }

    fn steps(&self, cx: &mut Context<Self>) -> Surface {
        let label = px(56.);
        scaffold::section("Steps and labels", cx)
            .child(Self::sample(
                "Half a decibel from −6 to +6, labelled with sign and unit",
                self.slider(2, "Bass gain, decibels", cx)
                    .range(-6.0..=6.0)
                    .step(0.5)
                    .value_label(decibels)
                    .value_label_width(label),
                cx,
            ))
            .child(Self::sample(
                "Five positions with stops, and no label: the track runs to the edge",
                self.slider(3, "Noise cancelling strength", cx).range(0.0..=4.0).step(1.0).stops(),
                cx,
            ))
            .child(Self::sample(
                "0에서 20까지 한 단계씩, 단위와 함께",
                self.slider(4, "주변 소리 크기", cx)
                    .range(0.0..=20.0)
                    .step(1.0)
                    .value_label(|value| format!("{value:.0}단계"))
                    .value_label_width(label),
                cx,
            ))
    }

    fn popover(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let setting = |name: &'static str, slider: Slider| {
            div().flex().flex_col().child(Text::label(name).muted()).child(slider)
        };
        Surface::floating()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(312.))
            .gap(theme.space(Space::Small))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(Text::title("Headset 01").truncate())
                    .child(Text::label("Connected · 연결됨").muted()),
            )
            // The group and the sliders share their left and right edges.
            .child(
                ButtonGroup::new("mode")
                    .accessibility_label("Noise control")
                    .segment(Segment::new(0, "Off"))
                    .segment(Segment::new(1, "Noise cancelling"))
                    .segment(Segment::new(2, "Ambient"))
                    .selected(2)
                    .size(ControlSize::Compact)
                    .full_width(),
            )
            .child(setting(
                "Ambient sound level",
                self.slider(5, "Ambient sound level", cx)
                    .range(0.0..=20.0)
                    .step(1.0)
                    .stops()
                    .value_label(|value| format!("{value:.0}"))
                    .value_label_width(px(24.)),
            ))
            .child(setting(
                "주변 소리 크기",
                self.slider(6, "주변 소리 크기", cx)
                    .range(0.0..=20.0)
                    .step(1.0)
                    .value_label(|value| format!("{value:.0}"))
                    .value_label_width(px(24.)),
            ))
    }
}
