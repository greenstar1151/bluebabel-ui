//! The Scroll area page: surface tones, no-overflow absence and track insets.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

const OVERLAY_HEIGHT: f32 = 48.0;

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page).into()
}

/// Scrolls each sample so the overlay thumbs appear together, hovers a thumb to
/// show its active width and opacity, scrolls the inset sample to its end, and
/// waits for the idle fade-out.
pub fn demo() -> Vec<Step> {
    vec![
        Step::Wait(400),
        Step::Scroll("tone-background", -155.),
        Step::Scroll("tone-surface", -155.),
        Step::Scroll("tone-raised", -155.),
        Step::Scroll("no-overflow", -155.),
        // Small scroll puts the first item partway beneath the translucent strip
        // while keeping the thumb near the top of its inset track.
        Step::Scroll("with-inset", -30.),
        Step::Wait(250),
        Step::Capture("scrolling"),
        // Hover the thumb on the middle tone card and scroll the inset sample
        // to the bottom so both top and bottom track insets are shown.
        Step::HoverAt("tone-surface", 0.965),
        Step::Scroll("with-inset", -500.),
        Step::Wait(250),
        Step::Capture("thumb-hover"),
        Step::Leave,
        Step::Wait(1800),
        Step::Capture("idle"),
    ]
}

struct Page;

const OVERFLOW_ITEMS: [(&str, &str); 14] = [
    ("Entry 01", "Input routing"),
    ("Entry 02", "Output balance"),
    ("Entry 03", "Sample rate"),
    ("Entry 04", "Buffer length"),
    ("Entry 05", "Clock source"),
    ("Entry 06", "Filter slope"),
    ("Entry 07", "Gain staging"),
    ("Entry 08", "Noise gate"),
    ("Entry 09", "Level meter"),
    ("Entry 10", "Channel link"),
    ("Entry 11", "Phase invert"),
    ("Entry 12", "Trim offset"),
    ("Entry 13", "Signal path"),
    ("Entry 14", "Diagnostic log"),
];

const SHORT_ITEMS: [(&str, &str); 3] =
    [("Entry 01", "Input routing"), ("Entry 02", "Output balance"), ("Entry 03", "Sample rate")];

fn row(title: &'static str, detail: &'static str, bordered: bool, cx: &App) -> Div {
    let theme = cx.theme();
    let mut item = div()
        .flex()
        .items_center()
        .justify_between()
        .gap(theme.space(Space::Small))
        .py(theme.space(Space::Small))
        .child(Text::body(title).truncate())
        .child(Text::label(detail).muted().truncate());
    if bordered {
        item = item.border_b_1().border_color(theme.palette().outline);
    }
    item
}

fn item_list(
    id: &'static str,
    target_name: &'static str,
    items: &[(&'static str, &'static str)],
    height: Pixels,
    cx: &App,
) -> impl IntoElement + use<> {
    let theme = cx.theme();
    let count = items.len();
    let mut area =
        ScrollArea::new(id).h(height).w_full().pr(theme.space(Space::Large)).flex().flex_col();
    for (index, &(title, detail)) in items.iter().enumerate() {
        area = area.child(row(title, detail, index + 1 < count, cx));
    }
    demo::target(target_name, area)
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let gap = theme.space(Space::Medium);
        scaffold::page(
            "Scroll area",
            "Vertical scrolling with a slim overlay thumb that appears on scroll or edge hover and fades out when idle.",
            cx,
        )
        .child(self.tones(cx))
        .child(
            div()
                .flex()
                .items_stretch()
                .gap(gap)
                .child(self.no_overflow(cx))
                .child(self.with_top_inset(cx)),
        )
    }
}

impl Page {
    fn tones(&self, cx: &App) -> Div {
        let theme = *cx.theme();
        let palette = theme.palette();
        let gap = theme.space(Space::Medium);
        let list_height = px(208.);

        // Directly on the window background tone, with a hairline boundary so
        // the viewport edge and thumb alignment are easy to read.
        let on_background = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(theme.space(Space::Small))
            .p(theme.space(Space::Large))
            .rounded(theme.radius(Radius::Large))
            .bg(palette.background)
            .border_1()
            .border_color(palette.outline)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(Text::body("Background").weight(TextWeight::Medium))
                    .child(Text::label("palette.background").muted()),
            )
            .child(item_list(
                "tone-background",
                "tone-background",
                &OVERFLOW_ITEMS,
                list_height,
                cx,
            ));

        let on_surface = Surface::new()
            .padding(Space::Large)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(theme.space(Space::Small))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(Text::body("Surface").weight(TextWeight::Medium))
                    .child(Text::label("palette.surface").muted()),
            )
            .child(item_list("tone-surface", "tone-surface", &OVERFLOW_ITEMS, list_height, cx));

        // A raised surface rests inside an island, matching the surface hierarchy.
        let on_raised =
            Surface::new().padding(Space::Small).flex().flex_col().flex_1().min_w_0().child(
                Surface::raised()
                    .padding(Space::Medium)
                    .flex()
                    .flex_col()
                    .flex_1()
                    .gap(theme.space(Space::Small))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .child(Text::body("Raised").weight(TextWeight::Medium))
                            .child(Text::label("palette.surface_raised").muted()),
                    )
                    .child(item_list(
                        "tone-raised",
                        "tone-raised",
                        &OVERFLOW_ITEMS,
                        list_height,
                        cx,
                    )),
            );

        div()
            .flex()
            .items_stretch()
            .gap(gap)
            .child(on_background)
            .child(on_surface)
            .child(on_raised)
    }

    fn no_overflow(&self, cx: &App) -> Surface {
        let theme = *cx.theme();
        Surface::new()
            .padding(Space::Large)
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(theme.space(Space::Small))
            .child(Text::title("Without overflow"))
            .child(
                Text::label("Three items fit inside the viewport, so the thumb stays absent.")
                    .muted()
                    .wrap(),
            )
            .child(item_list("no-overflow", "no-overflow", &SHORT_ITEMS, px(208.), cx))
    }

    fn with_top_inset(&self, cx: &App) -> Div {
        let theme = *cx.theme();
        let palette = theme.palette();
        let radius = theme.radius(Radius::Large);
        let count = OVERFLOW_ITEMS.len();
        let card_height = px(296.);

        let mut area = ScrollArea::new("with-inset")
            .w_full()
            .h(card_height)
            .scrollbar_inset_top(px(OVERLAY_HEIGHT))
            .scrollbar_inset_bottom(radius)
            .pt(px(OVERLAY_HEIGHT) + theme.space(Space::Small))
            .pb(theme.space(Space::Large))
            .px(theme.space(Space::ExtraLarge))
            .flex()
            .flex_col();
        for (index, &(title, detail)) in OVERFLOW_ITEMS.iter().enumerate() {
            area = area.child(row(title, detail, index + 1 < count, cx));
        }

        // Translucent strip over the top of the scroll area: content scrolls
        // behind it while the thumb starts below it.
        let overlay = div()
            .absolute()
            .top_0()
            .left_0()
            .right_0()
            .h(px(OVERLAY_HEIGHT))
            .px(theme.space(Space::ExtraLarge))
            .flex()
            .items_center()
            .justify_between()
            .rounded_t(radius)
            .bg(palette.surface.opacity(0.88))
            .border_b_1()
            .border_color(palette.outline)
            .child(Text::body("Overlay header").weight(TextWeight::Medium))
            .child(Text::label("48 px top inset").muted());

        div().flex().flex_col().flex_1().min_w_0().child(
            Surface::new()
                .padding(Space::None)
                .relative()
                .h(card_height)
                .w_full()
                .flex()
                .flex_col()
                .child(demo::target("with-inset", area))
                .child(overlay),
        )
    }
}
