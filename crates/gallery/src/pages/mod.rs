//! The gallery's pages, one module each.
//!
//! A page module has a `build` function that returns the page's view, and a
//! `demo` function when it has scripted input. Layout comes from
//! [`crate::scaffold`]; elements a script points at are wrapped in
//! [`crate::demo::target`].

mod battery;
mod button;
mod button_group;
mod diagnostics;
mod feedback;
mod quick_controls;
mod scroll_area;
mod slider;
mod surface;
mod switch;
mod text;

use gpui_kit::{AnyView, App, Window};

use crate::demo::Step;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Page {
    Text,
    Surface,
    ScrollArea,
    Button,
    ButtonGroup,
    Switch,
    Slider,
    Battery,
    QuickControls,
    Diagnostics,
    Feedback,
}

impl Page {
    /// Every page, in the order the page list shows them.
    pub const ALL: [Page; 11] = [
        Page::Text,
        Page::Surface,
        Page::ScrollArea,
        Page::Button,
        Page::ButtonGroup,
        Page::Switch,
        Page::Slider,
        Page::Battery,
        Page::QuickControls,
        Page::Diagnostics,
        Page::Feedback,
    ];

    /// The name `--page` takes.
    pub fn name(self) -> &'static str {
        match self {
            Page::Text => "text",
            Page::Surface => "surface",
            Page::ScrollArea => "scroll_area",
            Page::Button => "button",
            Page::ButtonGroup => "button_group",
            Page::Switch => "switch",
            Page::Slider => "slider",
            Page::Battery => "battery",
            Page::QuickControls => "quick_controls",
            Page::Diagnostics => "diagnostics",
            Page::Feedback => "feedback",
        }
    }

    /// The name the page list shows.
    pub fn title(self) -> &'static str {
        match self {
            Page::Text => "Text",
            Page::Surface => "Surface",
            Page::ScrollArea => "Scroll area",
            Page::Button => "Button",
            Page::ButtonGroup => "Button group",
            Page::Switch => "Switch",
            Page::Slider => "Slider",
            Page::Battery => "Battery",
            Page::QuickControls => "Quick controls",
            Page::Diagnostics => "Diagnostics",
            Page::Feedback => "Feedback",
        }
    }

    pub fn from_name(name: &str) -> Option<Page> {
        Page::ALL.into_iter().find(|page| page.name() == name)
    }

    pub fn build(self, window: &mut Window, cx: &mut App) -> AnyView {
        match self {
            Page::Text => text::build(cx),
            Page::Surface => surface::build(cx),
            Page::ScrollArea => scroll_area::build(cx),
            Page::Button => button::build(cx),
            Page::ButtonGroup => button_group::build(cx),
            Page::Switch => switch::build(cx),
            Page::Slider => slider::build(cx),
            Page::Battery => battery::build(cx),
            Page::QuickControls => quick_controls::build(cx),
            Page::Diagnostics => diagnostics::build(window, cx),
            Page::Feedback => feedback::build(cx),
        }
    }

    /// The scripted input `--demo` plays on this page; empty for a page
    /// that has none.
    pub fn demo(self) -> Vec<Step> {
        match self {
            Page::ScrollArea => scroll_area::demo(),
            Page::Button => button::demo(),
            Page::ButtonGroup => button_group::demo(),
            Page::Switch => switch::demo(),
            Page::Slider => slider::demo(),
            Page::Battery => battery::demo(),
            Page::QuickControls => quick_controls::demo(),
            Page::Diagnostics => diagnostics::demo(),
            Page::Feedback => feedback::demo(),
            Page::Text | Page::Surface => Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn page_names_are_unique_and_round_trip() {
        for page in Page::ALL {
            assert_eq!(Page::from_name(page.name()), Some(page));
            assert_eq!(Page::ALL.iter().filter(|other| other.name() == page.name()).count(), 1);
        }
        assert_eq!(Page::from_name("Text"), None);
    }
}
