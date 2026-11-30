//! Layout pieces the pages share, so that every page reads the same way.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

/// A page: a heading, one line about the component, then its sections.
pub fn page(title: &'static str, summary: &'static str, cx: &App) -> Div {
    let theme = cx.theme();
    div().flex().flex_col().gap(theme.space(Space::Medium)).child(
        div()
            .flex()
            .flex_col()
            .px(theme.space(Space::Small))
            .child(Text::heading(title).id("page-title"))
            .child(Text::body(summary).muted().wrap()),
    )
}

/// An island with a title. Samples are added as children.
pub fn section(title: &'static str, cx: &App) -> Surface {
    Surface::new().flex().flex_col().gap(cx.theme().space(Space::Medium)).child(Text::title(title))
}

/// A sample with a caption under it.
pub fn sample(caption: &'static str, element: impl IntoElement, cx: &App) -> Div {
    div()
        .flex()
        .flex_col()
        .items_start()
        .gap(cx.theme().space(Space::ExtraSmall))
        .child(element)
        .child(Text::label(caption).muted())
}

/// A plus sign in the inherited text colour, for icon slots.
pub fn plus_icon() -> impl IntoElement {
    canvas(
        |_, _, _| (),
        |bounds, _, window, _| {
            let color = window.text_style().color;
            let stroke = px(2.);
            let center = bounds.center();
            for bar in [size(bounds.size.width, stroke), size(stroke, bounds.size.height)] {
                window.paint_quad(
                    fill(Bounds::centered_at(center, bar), color).corner_radii(stroke / 2.),
                );
            }
        },
    )
    .size(px(12.))
}
