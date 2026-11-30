//! The Switch page: states, labels and settings rows in a compact popover.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page { on: [false, true, false, true, true, false, true] }).into()
}

/// Hover, press, one toggle caught while the thumb travels, three toggles in
/// quick succession, the keyboard focus outline, and a click on a label.
pub fn demo() -> Vec<Step> {
    let hold = Step::Wait(1200);
    let mid_flight = Step::Wait(70);
    let quick = Step::Wait(90);
    vec![
        Step::Wait(900),
        Step::Hover("plain"),
        hold,
        Step::Capture("hover"),
        Step::Press("plain"),
        hold,
        Step::Capture("pressed"),
        Step::Release,
        mid_flight,
        Step::Capture("turning-on"),
        hold,
        Step::Capture("on"),
        // Each toggle arrives before the thumb has reached the end the last
        // one sent it to.
        Step::Press("plain"),
        Step::Release,
        quick,
        Step::Press("plain"),
        Step::Release,
        quick,
        Step::Press("plain"),
        Step::Release,
        mid_flight,
        Step::Capture("rapid"),
        hold,
        Step::Capture("rapid-settled"),
        Step::Leave,
        // The press left focus on the switch. One stop back and forward
        // again returns to it with the keyboard.
        Step::Key("shift-tab"),
        Step::Key("tab"),
        hold,
        Step::Capture("focus"),
        Step::Key("space"),
        mid_flight,
        Step::Capture("key-turning-on"),
        Step::Press("labelled"),
        Step::Release,
        Step::Leave,
        hold,
        Step::Capture("label-clicked"),
    ]
}

struct Page {
    /// The value of every switch on the page, by position.
    on: [bool; 7],
}

impl Page {
    /// A switch that shows and changes the value at `index`.
    fn switch(&self, index: usize, cx: &mut Context<Self>) -> Switch {
        Switch::new(("switch", index)).checked(self.on[index]).on_change(cx.listener(
            move |page, on: &bool, _, cx| {
                page.on[index] = *on;
                cx.notify();
            },
        ))
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        scaffold::page(
            "Switch",
            "A setting that is on or off and takes effect at once. The thumb travels on a spring that keeps its speed when the value changes again mid-way.",
            cx,
        )
        .child(self.states(cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::Medium))
                .child(self.labels(cx).flex_1().min_w_0())
                .child(self.popover(cx)),
        )
    }
}

impl Page {
    fn states(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        scaffold::section("States", cx).child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::ExtraExtraLarge))
                .child(scaffold::sample(
                    "Off",
                    demo::target("plain", self.switch(0, cx).accessibility_label("Auto pause")),
                    cx,
                ))
                .child(scaffold::sample(
                    "On",
                    self.switch(1, cx).accessibility_label("Auto pause"),
                    cx,
                ))
                .child(scaffold::sample(
                    "Disabled, off",
                    Switch::new("disabled-off").accessibility_label("Auto pause").disabled(true),
                    cx,
                ))
                .child(scaffold::sample(
                    "Disabled, on",
                    Switch::new("disabled-on")
                        .accessibility_label("Auto pause")
                        .checked(true)
                        .disabled(true),
                    cx,
                )),
        )
    }

    fn labels(&self, cx: &mut Context<Self>) -> Surface {
        scaffold::section("With a label", cx)
            .child(
                Text::label(
                    "Label and track are one control: a click on either toggles it. Rows that fill the width keep their tracks in one column.",
                )
                .muted()
                .wrap(),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(demo::target(
                        "labelled",
                        self.switch(2, cx).label("Auto pause").full_width(),
                    ))
                    .child(self.switch(3, cx).label("자동 일시 정지").full_width())
                    .child(
                        Switch::new("labelled-disabled")
                            .label("Touch controls")
                            .checked(true)
                            .disabled(true)
                            .full_width(),
                    ),
            )
    }

    fn popover(&self, cx: &mut Context<Self>) -> Surface {
        Surface::floating()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(312.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .pb(cx.theme().space(Space::Small))
                    .child(Text::title("Headset 01").truncate())
                    .child(Text::label("Connected · 연결됨").muted()),
            )
            .child(self.switch(4, cx).label("Pause when a headphone is removed").full_width())
            .child(self.switch(5, cx).label("대화를 감지하면 주변 소리 듣기").full_width())
            .child(
                self.switch(6, cx)
                    .label("Connect to two devices at the same time, and switch to the one that starts playing")
                    .full_width(),
            )
            .child(Switch::new("popover-disabled").label("터치 조작").disabled(true).full_width())
    }
}
