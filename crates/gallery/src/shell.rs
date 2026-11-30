//! The gallery window: a page list beside the selected page.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::pages::Page;

pub struct Shell {
    page: Page,
    content: AnyView,
    /// Tab is dispatched along the focus path, so the window needs a focused
    /// element for keyboard traversal to start from.
    focus: FocusHandle,
}

impl Shell {
    pub fn new(
        page: Page,
        follow_system: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        if follow_system {
            cx.observe_window_appearance(window, |_, window, cx| {
                Theme::set_appearance(window.appearance(), cx);
            })
            .detach();
        }
        let focus = cx.focus_handle();
        focus.focus(window, cx);
        Shell { page, content: page.build(window, cx), focus }
    }

    fn open(&mut self, page: Page, window: &mut Window, cx: &mut Context<Self>) {
        if page != self.page {
            self.page = page;
            self.content = page.build(window, cx);
            cx.notify();
        }
    }
}

impl Render for Shell {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let palette = theme.palette();

        let mut pages =
            Surface::new().padding(Space::Medium).flex().flex_col().flex_none().w(px(184.)).child(
                div()
                    .px(theme.space(Space::Small))
                    .pt(theme.space(Space::ExtraSmall))
                    .pb(theme.space(Space::Small))
                    .child(Text::title("bluebabel-ui").id("gallery-title")),
            );
        for page in Page::ALL {
            let selected = page == self.page;
            pages = pages.child(
                Button::new(page.name())
                    .label(page.title())
                    .size(ControlSize::Compact)
                    .variant(if selected { ButtonVariant::Tonal } else { ButtonVariant::Text })
                    .full_width()
                    .on_click(
                        cx.listener(move |shell, _, window, cx| shell.open(page, window, cx)),
                    ),
            );
        }

        // A capture taken by `--demo` says which state it shows.
        if let Some(state) = crate::demo::captured(cx) {
            pages = pages.child(
                div()
                    .px(theme.space(Space::Small))
                    .pt(theme.space(Space::Medium))
                    .child(Text::label(format!("Demo: {state}")).muted().wrap()),
            );
        }
        div()
            .id("gallery")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .items_start()
            .gap(theme.space(Space::Large))
            .p(theme.space(Space::ExtraLarge))
            .bg(palette.background)
            .text_color(palette.on_surface)
            .child(div().id("page-list").max_h_full().flex_none().overflow_y_scroll().child(pages))
            .child(
                div()
                    .id("page")
                    .flex_1()
                    .min_w_0()
                    .h_full()
                    .overflow_y_scroll()
                    .child(self.content.clone()),
            )
    }
}
