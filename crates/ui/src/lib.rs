//! Components for GPUI that follow Material 3 Expressive guidelines.
//!
//! Behaviour (focus, keyboard, accessibility roles) comes from `gpui-base`;
//! this crate owns appearance. Colours, shape, type and motion are read from
//! [`Theme`], which wraps the plain-data tokens.

use bluebabel_ui_tokens::{ColorRoles, Tokens};
use gpui::{App, Global, Hsla, Rgba, WindowAppearance, rgb};

pub use bluebabel_ui_tokens as tokens;

/// The active tokens and appearance, stored as a GPUI global.
#[derive(Clone, Copy, Debug)]
pub struct Theme {
    pub tokens: Tokens,
    pub dark: bool,
}

impl Global for Theme {}

impl Theme {
    pub fn colors(&self) -> &ColorRoles {
        if self.dark { &self.tokens.dark } else { &self.tokens.light }
    }

    /// The theme installed by [`init`].
    pub fn get(cx: &App) -> &Theme {
        cx.global::<Theme>()
    }
}

/// Converts a 0xRRGGBB token into a GPUI colour.
pub fn color(token: u32) -> Hsla {
    let rgba: Rgba = rgb(token);
    rgba.into()
}

/// Installs the default theme for the given window appearance. Call once
/// after `gpui_kit::init`.
pub fn init(appearance: WindowAppearance, cx: &mut App) {
    let dark = matches!(appearance, WindowAppearance::Dark | WindowAppearance::VibrantDark);
    cx.set_global(Theme { tokens: Tokens::DEFAULT, dark });
}
