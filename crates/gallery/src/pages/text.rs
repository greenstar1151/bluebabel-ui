//! The Text page: type roles, weights, numerals, overflow, tracking, colour.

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
        let gap = cx.theme().space(Space::Medium);
        scaffold::page(
            "Text",
            "Strings set in the type roles, tracked per string: −0.4 px for Latin, −0.04 em once a string has Hangul.",
            cx,
        )
        .child(roles(cx))
        .child(div().flex().gap(gap).child(weights(cx).flex_1()).child(numerals(cx).flex_1()))
        .child(overflow(cx))
        .child(div().flex().gap(gap).child(tracking(cx).flex_1()).child(colour(cx).flex_1()))
    }
}

fn roles(cx: &App) -> Surface {
    let theme = cx.theme();
    let typography = theme.tokens.typography;
    let mut section = scaffold::section("Type roles", cx);
    for (role, name, style, english, korean) in [
        (TextRole::Heading, "Heading", typography.heading, "Headset controls", "헤드셋 제어"),
        (TextRole::Title, "Title", typography.title, "Noise control", "노이즈 제어"),
        (
            TextRole::Body,
            "Body",
            typography.body,
            "Ambient sound lets the outside in.",
            "주변 소리 모드는 바깥 소리를 들려줍니다.",
        ),
        (
            TextRole::Label,
            "Label",
            typography.label,
            "Left earbud, charging",
            "왼쪽 이어버드, 충전 중",
        ),
    ] {
        let caption = format!("{name} {}/{} · {}", style.size, style.line_height, style.weight);
        section = section.child(
            div()
                .flex()
                .items_center()
                .gap(theme.space(Space::Large))
                .child(div().flex_none().w(px(132.)).child(Text::label(caption).muted()))
                .child(div().flex_1().child(Text::new(role, english)))
                .child(div().flex_1().child(Text::new(role, korean))),
        );
    }
    section
}

fn weights(cx: &App) -> Surface {
    let theme = cx.theme();
    let mut section = scaffold::section("Weights", cx);
    for (weight, name) in [
        (TextWeight::Regular, "Regular 400"),
        (TextWeight::Medium, "Medium 500"),
        (TextWeight::Semibold, "Semibold 600"),
    ] {
        section = section.child(
            div()
                .flex()
                .items_center()
                .gap(theme.space(Space::Medium))
                .child(div().flex_none().w(px(84.)).child(Text::label(name).muted()))
                .child(div().flex_1().child(Text::body("Battery level").weight(weight)))
                .child(div().flex_1().child(Text::body("배터리 잔량").weight(weight))),
        );
    }
    section
}

fn numerals(cx: &App) -> Surface {
    let theme = cx.theme();
    let values = ["111.1 %", "888.8 %", "47.0 %"];
    let column = |caption: &'static str, tabular: bool| {
        let mut numbers = div().flex().flex_col().items_end();
        for value in values {
            let text = Text::title(value);
            numbers = numbers.child(if tabular { text.tabular() } else { text });
        }
        scaffold::sample(caption, numbers, cx)
    };
    scaffold::section("Numerals", cx).child(
        div()
            .flex()
            .gap(theme.space(Space::ExtraLarge))
            .child(column("Proportional", false))
            .child(column("Tabular", true)),
    )
}

fn overflow(cx: &App) -> Surface {
    let theme = cx.theme();
    let english = "Ambient sound lets the outside in.";
    let korean = "주변 소리 모드는 바깥 소리를 들려줍니다.";
    let boxed = |caption: &'static str, text: Text| {
        Surface::raised()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .gap(theme.space(Space::ExtraSmall))
            .child(Text::label(caption).muted())
            .child(text)
    };
    scaffold::section("Overflow", cx).child(
        div()
            .flex()
            .items_start()
            .gap(theme.space(Space::Medium))
            .child(boxed("Truncate", Text::body(english).truncate()))
            .child(boxed("Truncate", Text::body(korean).truncate()))
            .child(boxed("Wrap", Text::body(english).wrap()))
            .child(boxed("Wrap", Text::body(korean).wrap())),
    )
}

fn tracking(cx: &App) -> Surface {
    let theme = cx.theme();
    let typography = theme.tokens.typography;
    let untracked = |text: &'static str| {
        div()
            .font_family(typography.family)
            .text_size(px(typography.body.size))
            .line_height(px(typography.body.line_height))
            .child(text)
    };
    let pair = |text: &'static str| {
        div().flex().flex_col().items_start().child(Text::body(text)).child(untracked(text))
    };
    scaffold::section("Tracking", cx)
        .child(Text::label("Each pair: tracked, then the same string as GPUI sets it.").muted())
        .child(pair("Noise cancelling and ambient sound"))
        .child(pair("노이즈 캔슬링과 주변 소리 모드"))
}

fn colour(cx: &App) -> Surface {
    let theme = cx.theme();
    let palette = theme.palette();
    scaffold::section("Colour", cx)
        .child(Text::body("Inherited from the surface"))
        .child(Text::body("Muted, for secondary text").muted())
        .child(Text::body("Error role, set explicitly").color(palette.error))
        .child(
            div().flex().child(
                div()
                    .px(theme.space(Space::Medium))
                    .py(theme.space(Space::ExtraSmall))
                    .rounded(theme.radius(Radius::Small))
                    .bg(palette.accent)
                    .text_color(palette.on_accent)
                    .child(Text::body("Inherited from an accent fill · 강조 채움")),
            ),
        )
}
