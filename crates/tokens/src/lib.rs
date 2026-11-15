//! Design tokens as plain data.
//!
//! This crate has no GPUI dependency, so tokens can be tested headless and
//! generated from an external design system. Values are in logical pixels and
//! milliseconds; colours are 0xRRGGBB.

/// The neutral colour roles of one appearance.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ColorRoles {
    /// Window background behind every surface.
    pub background: u32,
    /// A workspace island resting on the background.
    pub surface: u32,
    /// A grouped or hovered area inside a surface.
    pub surface_raised: u32,
    /// Hairline separators and floating-surface boundaries.
    pub outline: u32,
    pub on_surface: u32,
    pub on_surface_muted: u32,
    /// Fill of primary actions and selected controls.
    pub accent: u32,
    pub on_accent: u32,
    /// Quiet fill for related controls.
    pub accent_surface: u32,
    pub on_accent_surface: u32,
    pub error: u32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShapeScale {
    /// Inputs and small details.
    pub small: f32,
    /// Contained controls and menus.
    pub medium: f32,
    /// Workspace islands.
    pub large: f32,
    /// Spacious empty states.
    pub extra_large: f32,
}

/// A damped spring, in the parameters Compose and Material 3 Expressive use.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SpringSpec {
    /// 1.0 is critically damped; below 1.0 overshoots.
    pub damping_ratio: f32,
    pub stiffness: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MotionScheme {
    /// Position, size and shape. May overshoot.
    pub spatial_fast: SpringSpec,
    pub spatial_default: SpringSpec,
    pub spatial_slow: SpringSpec,
    /// Colour and opacity. Never overshoots.
    pub effects_fast: SpringSpec,
    pub effects_default: SpringSpec,
    pub effects_slow: SpringSpec,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeStyle {
    pub size: f32,
    pub line_height: f32,
    /// CSS-style weight, 100 to 900.
    pub weight: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TypeScale {
    pub family: &'static str,
    pub heading: TypeStyle,
    pub title: TypeStyle,
    pub body: TypeStyle,
    pub label: TypeStyle,
    /// Tracking for Latin text, in logical pixels.
    pub tracking_latin_px: f32,
    /// Tracking for Hangul text, in em.
    pub tracking_hangul_em: f32,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tokens {
    pub light: ColorRoles,
    pub dark: ColorRoles,
    pub shape: ShapeScale,
    pub motion: MotionScheme,
    pub typography: TypeScale,
}

impl Tokens {
    /// The monochrome default: accent follows the foreground, and selected
    /// controls invert foreground and background.
    pub const DEFAULT: Tokens = Tokens {
        light: ColorRoles {
            background: 0xf3f3f3,
            surface: 0xffffff,
            surface_raised: 0xeaeaea,
            outline: 0xd9d9d9,
            on_surface: 0x202020,
            on_surface_muted: 0x666666,
            accent: 0x202020,
            on_accent: 0xffffff,
            accent_surface: 0xe5e5e5,
            on_accent_surface: 0x202020,
            error: 0xad3026,
        },
        dark: ColorRoles {
            background: 0x101010,
            surface: 0x1c1c1c,
            surface_raised: 0x2b2b2b,
            outline: 0x3c3c3c,
            on_surface: 0xeeeeee,
            on_surface_muted: 0xacacac,
            accent: 0xeeeeee,
            on_accent: 0x171717,
            accent_surface: 0x353535,
            on_accent_surface: 0xeeeeee,
            error: 0xf59e94,
        },
        shape: ShapeScale { small: 12.0, medium: 20.0, large: 28.0, extra_large: 36.0 },
        motion: MotionScheme::EXPRESSIVE,
        typography: TypeScale {
            family: "Pretendard",
            heading: TypeStyle { size: 20.0, line_height: 28.0, weight: 600 },
            title: TypeStyle { size: 18.0, line_height: 26.0, weight: 500 },
            body: TypeStyle { size: 14.0, line_height: 21.7, weight: 400 },
            label: TypeStyle { size: 12.0, line_height: 18.6, weight: 400 },
            tracking_latin_px: -0.4,
            tracking_hangul_em: -0.04,
        },
    };
}

impl MotionScheme {
    /// Material 3 Expressive spring tokens (androidx `ExpressiveMotionTokens`).
    pub const EXPRESSIVE: MotionScheme = MotionScheme {
        spatial_fast: SpringSpec { damping_ratio: 0.6, stiffness: 800.0 },
        spatial_default: SpringSpec { damping_ratio: 0.8, stiffness: 380.0 },
        spatial_slow: SpringSpec { damping_ratio: 0.8, stiffness: 200.0 },
        effects_fast: SpringSpec { damping_ratio: 1.0, stiffness: 3800.0 },
        effects_default: SpringSpec { damping_ratio: 1.0, stiffness: 1600.0 },
        effects_slow: SpringSpec { damping_ratio: 1.0, stiffness: 800.0 },
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn effects_springs_never_overshoot() {
        let m = Tokens::DEFAULT.motion;
        for s in [m.effects_fast, m.effects_default, m.effects_slow] {
            assert!(s.damping_ratio >= 1.0);
        }
    }

    #[test]
    fn selected_controls_invert_foreground_and_background() {
        let t = Tokens::DEFAULT;
        assert_eq!(t.light.accent, t.light.on_surface);
        assert_eq!(t.dark.accent, t.dark.on_surface);
    }
}
