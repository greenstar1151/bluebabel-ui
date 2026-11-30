//! The Surface page: the three roles, the shape scale and padding.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::scaffold;

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page).into()
}

struct Page;

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        scaffold::page(
            "Surface",
            "Neutral islands separated by tone and rounding, never by a shadow.",
            cx,
        )
        .child(roles(cx))
        .child(shapes(cx))
        .child(paddings(cx))
    }
}

fn roles(cx: &App) -> Div {
    let theme = cx.theme();
    let gap = theme.space(Space::Medium);
    let group = |title: &'static str, detail: &'static str| {
        Surface::raised()
            .flex()
            .flex_col()
            .flex_1()
            .child(Text::body(title).weight(TextWeight::Medium))
            .child(Text::label(detail).muted())
    };
    let island = Surface::new()
        .flex()
        .flex_col()
        .flex_1()
        .gap(gap)
        .child(Text::title("Island"))
        .child(
            Text::body("A surface on the window background. 창 배경 위의 섬입니다.").muted().wrap(),
        )
        .child(
            div()
                .flex()
                .gap(gap)
                .child(group("Raised", "A group inside an island"))
                .child(group("돋움", "섬 안의 묶음")),
        );
    let floating = Surface::new().flex().flex_col().flex_1().gap(gap).child(Text::title("Beneath")).child(
        Surface::floating()
            .flex()
            .flex_col()
            .gap(theme.space(Space::ExtraSmall))
            .child(Text::body("Floating").weight(TextWeight::Medium))
            .child(
                Text::label("A thin boundary keeps it apart from a surface of its own tone. 얇은 경계선이 같은 색조의 면과 구분합니다.")
                    .muted()
                    .wrap(),
            ),
    );
    div().flex().items_start().gap(theme.space(Space::Large)).child(island).child(floating)
}

fn shapes(cx: &App) -> Div {
    let theme = cx.theme();
    let shape = theme.tokens.shape;
    let mut row = div().flex().gap(theme.space(Space::Large));
    for (radius, name, value) in [
        (Radius::Small, "Small", shape.small),
        (Radius::Medium, "Medium", shape.medium),
        (Radius::Large, "Large", shape.large),
        (Radius::ExtraLarge, "Extra large", shape.extra_large),
    ] {
        row = row.child(
            Surface::new()
                .radius(radius)
                .flex()
                .flex_col()
                .flex_1()
                .h(px(96.))
                .child(Text::body(name).weight(TextWeight::Medium))
                .child(Text::label(format!("{value} px radius")).muted()),
        );
    }
    row
}

fn paddings(cx: &App) -> Div {
    let theme = cx.theme();
    let palette = theme.palette();
    let mut row = div().flex().items_start().gap(theme.space(Space::Large));
    for (space, name) in [
        (Space::None, "None"),
        (Space::Small, "Small"),
        (Space::Medium, "Medium"),
        (Space::Large, "Large"),
        (Space::ExtraLarge, "Extra large"),
    ] {
        let caption = format!("{} px", f32::from(theme.space(space)));
        row = row.child(
            Surface::new().radius(Radius::Medium).padding(space).flex_1().child(
                div()
                    .flex()
                    .flex_col()
                    .p(theme.space(Space::Small))
                    .rounded(theme.radius(Radius::Small))
                    .bg(palette.surface_raised)
                    .child(Text::body(name).weight(TextWeight::Medium))
                    .child(Text::label(caption).muted()),
            ),
        );
    }
    row
}
