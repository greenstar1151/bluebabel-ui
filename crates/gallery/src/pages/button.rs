//! The Button page: variants, states, sizes and a compact popover.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page { activations: 0 }).into()
}

/// Hover, press and keyboard focus on the first button of each variant,
/// each held long enough to look at and saved under `--capture`.
pub fn demo() -> Vec<Step> {
    let hold = Step::Wait(1200);
    let back = Step::Key("shift-tab");
    let forward = Step::Key("tab");
    vec![
        Step::Wait(900),
        Step::Hover("filled"),
        hold,
        Step::Capture("hover-filled"),
        Step::Hover("text"),
        hold,
        Step::Capture("hover-text"),
        Step::Press("tonal"),
        hold,
        Step::Capture("pressed-tonal"),
        Step::Release,
        Step::Press("filled"),
        hold,
        Step::Capture("pressed-filled"),
        Step::Release,
        Step::Leave,
        // The press moved focus to the filled button. One stop back and
        // forward again returns to it with the keyboard.
        back,
        forward,
        hold,
        Step::Capture("focus-filled"),
        forward,
        forward,
        forward,
        hold,
        Step::Capture("focus-tonal"),
        forward,
        forward,
        forward,
        hold,
        Step::Capture("focus-text"),
        // Past the rest of the text row and the regular row, to the compact
        // icon button.
        forward,
        forward,
        forward,
        forward,
        forward,
        forward,
        forward,
        forward,
        forward,
        hold,
        Step::Capture("focus-compact"),
    ]
}

struct Page {
    activations: usize,
}

impl Page {
    fn count(&mut self, _: &ClickEvent, _: &mut Window, cx: &mut Context<Self>) {
        self.activations += 1;
        cx.notify();
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        scaffold::page(
            "Button",
            "Filled inverts the surface, tonal is a quiet fill, text has no container until it is hovered or pressed.",
            cx,
        )
        .child(self.variants(cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::Medium))
                .child(self.sizes(cx).flex_1())
                .child(self.popover(cx)),
        )
    }
}

impl Page {
    fn variants(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let mut section = scaffold::section("Variants", cx);
        for (variant, name, target) in [
            (ButtonVariant::Filled, "Filled", "filled"),
            (ButtonVariant::Tonal, "Tonal", "tonal"),
            (ButtonVariant::Text, "Text", "text"),
        ] {
            // Ids are unique across the page: buttons with one id would share
            // their focus and animation state.
            let button = |id: &'static str| {
                Button::new((id, variant as usize))
                    .variant(variant)
                    .on_click(cx.listener(Self::count))
            };
            section = section.child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.space(Space::Medium))
                    .child(div().flex_none().w(px(48.)).child(Text::label(name).muted()))
                    .child(demo::target(target, button("variant-english").label("Connect")))
                    .child(button("variant-korean").label("연결하기"))
                    .child(button("variant-icon").label("Add device").icon(scaffold::plus_icon()))
                    .child(button("variant-disabled").label("Connect").disabled(true))
                    .child(
                        button("variant-disabled-korean")
                            .label("기기 추가")
                            .icon(scaffold::plus_icon())
                            .disabled(true),
                    ),
            );
        }
        section.child(
            Text::label(format!(
                "Activated {} times. The last two buttons of each row are disabled.",
                self.activations
            ))
            .muted()
            .tabular(),
        )
    }

    fn sizes(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let outline = theme.palette().outline;
        // The dashed box is the area that responds to the pointer. It is
        // drawn behind the button and one pixel outside the area, so that it
        // never lies on a container that fills the area.
        let with_target = |button: Button| {
            let outside = px(-1.);
            div()
                .relative()
                .child(
                    div()
                        .absolute()
                        .top(outside)
                        .bottom(outside)
                        .left(outside)
                        .right(outside)
                        .border_1()
                        .border_dashed()
                        .border_color(outline),
                )
                .child(button)
        };
        let mut section = scaffold::section("Sizes", cx).child(
            Text::label(
                "Dashed boxes mark each pointer target, which is 44 px tall at both sizes.",
            )
            .muted()
            .wrap(),
        );
        for (size, name) in [(ControlSize::Regular, "Regular"), (ControlSize::Compact, "Compact")] {
            let button = |id: &'static str| {
                Button::new((id, size as usize)).size(size).on_click(cx.listener(Self::count))
            };
            section = section.child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme.space(Space::Small))
                    .child(div().flex_none().w(px(52.)).child(Text::label(name).muted()))
                    .child(with_target(
                        button("size-label").label("Pair").variant(ButtonVariant::Filled),
                    ))
                    .child(with_target(
                        button("size-icon-label").label("추가").icon(scaffold::plus_icon()),
                    ))
                    .child(bluebabel_ui::Tooltip::new(
                        ("add-device-tip", size as usize),
                        "Add device",
                        with_target(
                            button("size-icon")
                                .icon(scaffold::plus_icon())
                                .accessibility_label("Add device"),
                        ),
                    ))
                    .child(with_target(
                        button("size-text").label("Forget").variant(ButtonVariant::Text),
                    )),
            );
        }
        section
    }

    fn popover(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let compact = |id: &'static str| {
            Button::new(id).size(ControlSize::Compact).on_click(cx.listener(Self::count))
        };
        Surface::floating()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(248.))
            .gap(theme.space(Space::Small))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(Text::title("Headset 01").truncate())
                    .child(Text::label("Connected · 연결됨").muted()),
            )
            .child(
                compact("popover-settings")
                    .label("Open the sound settings for this headset")
                    .full_width(),
            )
            .child(
                div()
                    .flex()
                    .justify_between()
                    .child(
                        compact("popover-forget").label("연결 해제").variant(ButtonVariant::Text),
                    )
                    .child(compact("popover-done").label("Done").variant(ButtonVariant::Filled)),
            )
    }
}
