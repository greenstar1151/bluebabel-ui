//! Components for GPUI that follow Material 3 Expressive shape and motion
//! with a monochrome, neutral colour scheme.
//!
//! Behaviour (focus, keyboard, accessibility roles) comes from `gpui-base`;
//! this crate owns appearance. Colours, shape, type and motion are read from
//! [`Theme`], which wraps the plain-data tokens.
//! `use bluebabel_ui::prelude::*` brings the components into scope.
//!
//! # Starting up
//!
//! An application depends on GPUI and `gpui-base` itself, at the versions
//! this crate is built against, and at startup calls `gpui_base::init` and
//! [`init`] (or [`Theme::set`] with tokens of its own). Each window's root
//! view is a `gpui_base::Root`, which is what makes Tab move focus between
//! controls. Tab travels from the focused element, so one element of a
//! window, typically its outermost, tracks a focus handle that is given
//! focus when the window opens; in a window where nothing has focus, Tab
//! does nothing.
//!
//! # Values
//!
//! Components are controlled: the caller owns every value, passes it in on
//! each render and receives requested changes through callbacks.
//!
//! # Size
//!
//! A control is as wide as its content unless it is asked to fill its
//! container with `full_width()`. [`Slider`] and [`BatteryRow`] are the
//! exceptions: they have no content that gives them a width and always fill
//! their container. Every interactive control is at least 44 px in both
//! directions where it responds to the pointer, also where its visible
//! container is smaller.
//!
//! # Focus outline
//!
//! Keyboard focus is shown by an outline around the focused control's
//! container. It is painted outside the container, with a gap, and takes no
//! part in layout, so showing it moves nothing. Where the container is as
//! large as the control, as for a regular [`Button`], a [`ButtonGroup`]
//! segment or the track end of a [`Switch`], the outline lies outside the
//! control's box by the outline's offset plus its width: 6 px with the
//! default tokens. A container that clips its content, such as one with
//! hidden overflow or a scrolling area, must leave that much room around
//! such a control, or the outline is cut off.
//!
//! The outline shows while the keyboard was the last input: focus that
//! follows a click has none, and neither has focus the application moves
//! after a click, until a key is pressed.

mod battery;
mod button;
mod button_group;
mod filter_chip;
mod tooltip;
mod loading_indicator;
mod feedback;
mod virtual_list;
mod list_item;
mod setting_row;
mod popover;
mod select;
mod interaction;
mod motion;
mod search_field;
mod slider;
mod surface;
mod switch;
#[cfg(test)]
mod testing;
mod text;
mod theme;

pub use bluebabel_ui_tokens as tokens;

pub use battery::{Battery, BatteryReading, BatteryResolution, BatteryRow};
pub use button::{Button, ButtonVariant};
pub use button_group::{ButtonGroup, Segment, SegmentWidth};
pub use filter_chip::FilterChip;
pub use search_field::{SearchEvent, SearchField, SearchState};
pub use tooltip::Tooltip;
pub use loading_indicator::LoadingIndicator;
pub use feedback::{ConfirmDialog, Snackbar};
pub use virtual_list::VirtualList;
pub use list_item::ListItem;
pub use setting_row::SettingRow;
pub use popover::Popover;
pub use select::{Select, SelectOption};
pub use slider::Slider;
pub use surface::Surface;
pub use switch::Switch;
pub use text::{Text, TextRole, TextWeight};
pub use theme::{
    ActiveTheme, Appearance, ControlSize, Palette, Radius, Space, Theme, color, init, mix,
};

/// The names an application needs to build an interface from the components.
///
/// GPUI exports elements named `Text` and `Surface` of its own. A module that
/// glob-imports both GPUI and this prelude must import those two by name,
/// which takes precedence over either glob:
///
/// ```ignore
/// use bluebabel_ui::prelude::*;
/// use bluebabel_ui::{Surface, Text};
/// use gpui::*;
/// ```
pub mod prelude {
    pub use crate::{Select, SelectOption};
    pub use crate::Popover;
    pub use crate::SettingRow;
    pub use crate::ListItem;
    pub use crate::VirtualList;
    pub use crate::{ConfirmDialog, Snackbar};
    pub use crate::LoadingIndicator;
    pub use crate::Tooltip;
    pub use crate::{
        ActiveTheme, Appearance, Battery, BatteryReading, BatteryResolution, BatteryRow, Button,
        ButtonGroup, ButtonVariant, ControlSize, FilterChip, Radius, SearchEvent, SearchField,
        SearchState, Segment, SegmentWidth, Slider, Space, Surface, Switch, Text, TextRole,
        TextWeight, Theme,
    };
}
