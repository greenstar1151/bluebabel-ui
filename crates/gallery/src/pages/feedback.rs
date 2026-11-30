//! Feedback during a simulated preset backup.

use std::time::Duration;

use bluebabel_ui::prelude::*;
use bluebabel_ui::{ConfirmDialog, Snackbar, Text, Tooltip};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

const BACKUP_DELAY: Duration = Duration::from_millis(1400);
const BACKUP_HINT: &str = "Keep a local copy of the listening preset.";

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|cx| Page {
        saved: false,
        pending: None,
        save_focus: cx.focus_handle(),
        delete_focus: cx.focus_handle(),
    })
    .into()
}

pub fn demo() -> Vec<Step> {
    vec![
        Step::Wait(800),
        Step::Leave,
        Step::Hover("backup"),
        Step::Wait(750),
        Step::Capture("tooltip"),
        Step::Press("backup"),
        Step::Release,
        Step::Wait(160),
        Step::Capture("saving"),
        Step::Wait(1500),
        Step::Capture("saved"),
        Step::Press("remove-backup"),
        Step::Release,
        Step::Wait(200),
        Step::Capture("confirm"),
        Step::Key("escape"),
        Step::Wait(100),
        Step::Capture("cancelled"),
        Step::Press("remove-backup"),
        Step::Release,
        Step::Wait(100),
        Step::Key("tab"),
        Step::Key("enter"),
        Step::Wait(250),
        Step::Capture("undo"),
        Step::Key("tab"),
        Step::Key("enter"),
        Step::Wait(250),
        Step::Capture("restored"),
    ]
}

struct Page {
    saved: bool,
    pending: Option<Task<()>>,
    save_focus: FocusHandle,
    delete_focus: FocusHandle,
}

impl Page {
    fn save(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.saved || self.pending.is_some() {
            return;
        }
        self.pending = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor().timer(BACKUP_DELAY).await;
            let _ = this.update_in(cx, |this, window, cx| {
                this.set_saved(true, window, cx);
                Snackbar::new("Preset backed up").show(window, cx);
            });
        }));
        cx.notify();
    }

    fn set_saved(&mut self, saved: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.pending = None;
        self.saved = saved;
        let (previous, next) = if saved {
            (&self.save_focus, &self.delete_focus)
        } else {
            (&self.delete_focus, &self.save_focus)
        };
        if previous.is_focused(window) {
            next.focus(window, cx);
        }
        cx.notify();
    }

    fn remove(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let page = cx.weak_entity();
        ConfirmDialog::new(
            "Delete this backup?",
            "Your listening preset will stay in place.",
            "Delete backup",
        )
        .show(window, cx, move |window, cx| {
            let _ = page.update(cx, |this, cx| {
                this.set_saved(false, window, cx);
            });
            let page = page.clone();
            Snackbar::new("Backup deleted")
                .action("Undo", move |window, cx| {
                    let _ = page.update(cx, |this, cx| {
                        this.set_saved(true, window, cx);
                    });
                })
                .show(window, cx);
        });
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let gap = cx.theme().space(Space::Medium);
        let status = if self.pending.is_some() {
            "Backing up…"
        } else if self.saved {
            "Backup available"
        } else {
            "No backup yet"
        };
        let mut status_row = div()
            .id("backup-status")
            .role(Role::Status)
            .aria_label(status)
            .flex()
            .items_center()
            .gap(gap);
        if self.pending.is_some() {
            status_row =
                status_row.child(LoadingIndicator::new("backup-pending", status).decorative(true));
        }
        let save = Button::new("save-backup")
            .label("Back up preset")
            .variant(ButtonVariant::Filled)
            .track_focus(&self.save_focus)
            .disabled(self.pending.is_some() || self.saved)
            .accessibility_description(BACKUP_HINT)
            .on_click(cx.listener(|this, _, window, cx| this.save(window, cx)));
        let delete = Button::new("delete-backup")
            .label("Delete backup")
            .track_focus(&self.delete_focus)
            .disabled(!self.saved)
            .on_click(cx.listener(|this, _, window, cx| this.remove(window, cx)));
        scaffold::page(
            "Feedback",
            "Back up a listening preset, then delete or restore the copy.",
            cx,
        )
        .child(
            scaffold::section("Preset backup", cx)
                .child(status_row.child(Text::body(status).muted()))
                .child(
                    div()
                        .flex()
                        .flex_wrap()
                        .gap(gap)
                        .child(demo::target(
                            "backup",
                            Tooltip::new("backup-hint", BACKUP_HINT, save),
                        ))
                        .child(demo::target("remove-backup", delete)),
                ),
        )
    }
}
