use bluebabel_ui::{Theme, color};
use gpui_kit::*;

struct Gallery;

impl Render for Gallery {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *Theme::get(cx);
        let colors = *theme.colors();
        let shape = theme.tokens.shape;
        let typography = theme.tokens.typography;

        div()
            .size_full()
            .flex()
            .items_center()
            .justify_center()
            .bg(color(colors.background))
            .text_color(color(colors.on_surface))
            .font_family(typography.family)
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap_2()
                    .p_6()
                    .rounded(px(shape.large))
                    .bg(color(colors.surface))
                    .child(
                        div()
                            .text_size(px(typography.heading.size))
                            .font_weight(FontWeight::SEMIBOLD)
                            .child("bluebabel-ui"),
                    )
                    .child(
                        div()
                            .text_size(px(typography.body.size))
                            .text_color(color(colors.on_surface_muted))
                            .child("Component gallery"),
                    ),
            )
    }
}

fn main() {
    gpui_kit::application().run(|cx| {
        gpui_kit::init(cx);
        bluebabel_ui::init(cx.window_appearance(), cx);
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(720.), px(480.)),
                cx,
            ))),
            ..Default::default()
        };
        gpui_kit::open_window(options, cx, |_, cx| cx.new(|_| Gallery))
            .expect("failed to open the gallery window");
        cx.activate(true);
    });
}
