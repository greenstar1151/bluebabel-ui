//! Search, filter and copy a synthetic device trace.

mod trace;

use bluebabel_ui::prelude::*;
use bluebabel_ui::{MenuItem, Surface, Text, Toolbar};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};
use trace::{Category, Event, Filter};

pub fn build(window: &mut Window, cx: &mut App) -> AnyView {
    cx.new(|cx| Diagnostics::new(window, cx)).into()
}

impl Diagnostics {
    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| SearchState::new(window, cx));
        cx.subscribe(&input, |page: &mut Diagnostics, input, event: &SearchEvent, cx| {
            if matches!(event, SearchEvent::Change) {
                page.filter.query = input.read(cx).value().to_string();
                page.apply(cx);
            }
        })
        .detach();
        let events = trace::sample();
        let visible = (0..events.len()).collect();
        Diagnostics {
            input,
            filter: Filter::default(),
            events,
            visible,
            scroll: UniformListScrollHandle::new(),
        }
    }
}

pub fn demo() -> Vec<Step> {
    vec![
        Step::Wait(400),
        Step::Capture("all-events"),
        Step::Press("controls-filter"),
        Step::Release,
        Step::Wait(200),
        Step::Capture("connections"),
        Step::Press("connection-filter"),
        Step::Release,
        Step::Wait(200),
        Step::Capture("no-events"),
        Step::Press("reset-filters"),
        Step::Release,
        Step::Wait(200),
        Step::PressAt("copy-report", 0.9),
        Step::Release,
        Step::Wait(250),
        Step::Capture("report-menu"),
        Step::Key("enter"),
        Step::Wait(250),
        Step::Capture("confirm-identifiers"),
        Step::Key("escape"),
    ]
}

struct Diagnostics {
    input: Entity<SearchState>,
    filter: Filter,
    events: Vec<Event>,
    visible: Vec<usize>,
    scroll: UniformListScrollHandle,
}

impl Diagnostics {
    fn apply(&mut self, cx: &mut Context<Self>) {
        self.visible = self.filter.matches(&self.events);
        if !self.visible.is_empty() {
            self.scroll.scroll_to_item(0, ScrollStrategy::Top);
        }
        cx.notify();
    }

    fn reset(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.input.update(cx, |input, cx| input.set_value("", window, cx));
        self.filter = Filter::default();
        self.apply(cx);
    }

    fn chip(&self, category: Category, cx: &mut Context<Self>) -> impl IntoElement + use<> {
        let (id, checked) = match category {
            Category::Connection => ("connection-filter", self.filter.connection),
            Category::Control => ("controls-filter", self.filter.controls),
        };
        demo::target(
            id,
            FilterChip::new(id, category.label()).selected(checked).on_change(cx.listener(
                move |page, checked, _, cx| {
                    match category {
                        Category::Connection => page.filter.connection = *checked,
                        Category::Control => page.filter.controls = *checked,
                    }
                    page.apply(cx);
                },
            )),
        )
    }

    fn copy(&self, with_ids: bool, window: &mut Window, cx: &mut App) {
        let report = trace::report(&self.events, &self.visible, with_ids);
        let count = self.visible.len();
        let copy = move |window: &mut Window, cx: &mut App| {
            cx.write_to_clipboard(ClipboardItem::new_string(report.clone()));
            let noun = if count == 1 { "event" } else { "events" };
            Snackbar::new(format!("Copied {count} {noun} to the clipboard.")).show(window, cx);
        };
        if with_ids {
            ConfirmDialog::new(
                "Copy sample device IDs?",
                "The report will include an identifier for each sample device.",
                "Copy with IDs",
            )
            .show(window, cx, copy);
        } else {
            copy(window, cx);
        }
    }

    fn row(&self, index: usize, cx: &App) -> impl IntoElement + use<> {
        let event = &self.events[self.visible[index]];
        let theme = cx.theme();
        div()
            .id(("trace-event", self.visible[index]))
            .role(Role::ListItem)
            .aria_label(format!(
                "{}, {}, {}, {}",
                event.time,
                event.device,
                event.category.label(),
                event.message
            ))
            .h(px(52.))
            .w_full()
            .flex()
            .items_center()
            .gap(theme.space(Space::Large))
            .border_b_1()
            .border_color(theme.palette().outline)
            .child(Text::label(event.time.clone()).tabular().muted())
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .child(Text::body(event.message).truncate())
                    .child(
                        Text::label(format!("{} · {}", event.device, event.category.label()))
                            .muted()
                            .truncate(),
                    ),
            )
    }
}

impl Render for Diagnostics {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        let total = self.events.len();
        let count = self.visible.len();
        let actions = SplitButton::new("copy-trace", "Copy report", "Report options")
            .disabled(count == 0)
            .on_click(cx.listener(|page, _, window, cx| page.copy(false, window, cx)))
            .item(
                MenuItem::new("copy-with-ids", "Copy with sample IDs…")
                    .on_click(cx.listener(|page, _, window, cx| page.copy(true, window, cx))),
            );
        let results = if count == 0 {
            div()
                .flex()
                .flex_col()
                .items_start()
                .gap(theme.space(Space::Small))
                .py(theme.space(Space::Large))
                .child(Text::title("No matching events").id("empty-trace-title"))
                .child(
                    Text::body("Try another search or turn on a category.")
                        .id("empty-trace-help")
                        .muted()
                        .wrap(),
                )
                .child(demo::target(
                    "reset-filters",
                    Button::new("reset-filters")
                        .label("Reset filters")
                        .variant(ButtonVariant::Tonal)
                        .on_click(cx.listener(|page, _, window, cx| page.reset(window, cx))),
                ))
                .into_any_element()
        } else {
            VirtualList::new(
                "trace-events",
                "Filtered events",
                count,
                cx.processor(|page, range: std::ops::Range<usize>, _, cx| {
                    range.map(|index| page.row(index, cx)).collect()
                }),
            )
            .track_scroll(&self.scroll)
            .height((window.viewport_size().height * 0.58).clamp(px(208.), px(800.)))
            .into_any_element()
        };
        scaffold::page(
            "Diagnostics",
            "Search a sample device trace and copy the events you want to share.",
            cx,
        )
        .child(
            Surface::new()
                .flex()
                .flex_col()
                .gap(theme.space(Space::Medium))
                .child(SearchField::new(&self.input, "Search events"))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .gap(theme.space(Space::Small))
                        .child(self.chip(Category::Connection, cx))
                        .child(self.chip(Category::Control, cx)),
                )
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .items_center()
                        .justify_between()
                        .gap(theme.space(Space::Small))
                        .child(Text::title(format!("{count} of {total} events")).id("event-count"))
                        .child(
                            Toolbar::new("report-actions", "Report actions")
                                .child(demo::target("copy-report", actions)),
                        ),
                )
                .child(results),
        )
    }
}

#[cfg(all(test, feature = "capture"))]
mod tests {
    use super::Diagnostics;
    use bluebabel_ui::Appearance;
    use gpui_kit::base::Root;
    use gpui_kit::{AppContext, Context, Entity, Focusable, TestAppContext};

    #[gpui_kit::test]
    fn typed_query_drives_the_list_and_the_clipboard(cx: &mut TestAppContext) {
        cx.update(|cx| {
            gpui_kit::init(cx);
            bluebabel_ui::init(Appearance::Light, cx);
        });
        let mut page: Option<Entity<Diagnostics>> = None;
        let (_, cx) = cx.add_window_view(|window, cx: &mut Context<Root>| {
            let view = cx.new(|cx| Diagnostics::new(window, cx));
            page = Some(view.clone());
            Root::new(view, window, cx)
        });
        let page = page.unwrap();
        cx.update(|window, cx| {
            window.activate_window();
            window.draw(cx).clear(cx);
            page.read(cx).input.focus_handle(cx).focus(window, cx);
            window.draw(cx).clear(cx);
        });
        cx.simulate_input("earbuds");
        cx.update(|window, cx| {
            page.update(cx, |page, cx| {
                assert_eq!(page.visible.len(), 120);
                page.copy(false, window, cx);
            });
            let text = cx.read_from_clipboard().unwrap().text().unwrap();
            assert_eq!(text.lines().count(), 122);
            assert!(text.contains("Earbuds"));
            assert!(!text.contains("Headphones") && !text.contains("demo-eb-02"));
        });
    }
}
