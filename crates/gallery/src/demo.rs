//! Scripted input for `--demo`.
//!
//! A page marks the elements its script refers to with [`target`] and
//! returns a list of [`Step`]s. The steps are dispatched to the window as
//! GPUI input events from inside the process, so they take the same path as
//! real input: hover and press reach the components' listeners, and keys go
//! through the keymap. Each step is logged to standard output when it runs.

use std::{collections::HashMap, time::Duration};

use gpui_kit::*;

/// One scripted action.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Do nothing for this many milliseconds.
    Wait(u64),
    /// Move the pointer to the centre of a target.
    Hover(&'static str),
    /// Move the pointer to the centre of a target and hold the button down.
    Press(&'static str),
    /// Move the pointer to a point in a target, this fraction of its width
    /// from its left edge and halfway down. Points at one part of a control
    /// that cannot be wrapped on its own, such as a segment of a group.
    HoverAt(&'static str, f32),
    /// Move the pointer to that point and hold the button down.
    PressAt(&'static str, f32),
    /// Move the pointer to that point with the button still held, as a drag
    /// does. The first movement after a press starts the drag; the control
    /// follows from the second.
    DragTo(&'static str, f32),
    /// Let the button go where the pointer is.
    Release,
    /// Move the pointer out of the window.
    Leave,
    /// Scroll vertically by this many logical pixels at the centre of a target.
    /// Negative deltas scroll towards later content.
    Scroll(&'static str, f32),
    /// Press and release a key, named as in a keymap (`"tab"`, `"shift-tab"`).
    Key(&'static str),
    /// Save the window under this name when `--capture` is given.
    Capture(&'static str),
}

/// The name of the latest capture step, which the window shows so that a
/// saved image says which state it is of.
#[derive(Default)]
struct Captured(Option<&'static str>);

impl Global for Captured {}

/// The name of the latest capture step played in this run, if any.
pub fn captured(cx: &App) -> Option<&'static str> {
    cx.try_global::<Captured>().and_then(|captured| captured.0)
}

/// Where each target was last painted.
#[derive(Default)]
struct Targets(HashMap<&'static str, Bounds<Pixels>>);

impl Global for Targets {}

/// Names `element` so that a [`Step`] can point at it.
///
/// The element is wrapped in a box of its own size, which is a flex item
/// wherever the element would have been one.
pub fn target(name: &'static str, element: impl IntoElement) -> impl IntoElement {
    div().relative().child(element).child(
        canvas(
            move |bounds, _, cx| {
                cx.default_global::<Targets>().0.insert(name, bounds);
            },
            |_, _, _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_full(),
    )
}

/// Plays `steps` in `window`, one after another.
pub fn play(window: AnyWindowHandle, steps: Vec<Step>, cx: &mut App) {
    cx.spawn(async move |cx| {
        for step in steps {
            if let Step::Wait(milliseconds) = step {
                cx.background_executor().timer(Duration::from_millis(milliseconds)).await;
                continue;
            }
            println!("demo: {step:?}");
            let played = window.update(cx, |_, window, cx| dispatch(step, window, cx));
            if played.is_err() {
                // The window closed; there is nothing left to drive.
                return;
            }
        }
        println!("demo: done");
    })
    .detach();
}

fn dispatch(step: Step, window: &mut Window, cx: &mut App) {
    let point_in = |name: &str, fraction: f32, cx: &mut App| {
        let bounds = cx.default_global::<Targets>().0.get(name).copied();
        let bounds = bounds.unwrap_or_else(|| panic!("no demo target named {name:?} on this page"));
        point(bounds.left() + bounds.size.width * fraction, bounds.center().y)
    };
    let modifiers = Modifiers::default();
    let move_with = |pressed_button, position, window: &mut Window, cx: &mut App| {
        let event = MouseMoveEvent { position, pressed_button, modifiers };
        window.dispatch_event(PlatformInput::MouseMove(event), cx);
    };
    let move_to = |position, window: &mut Window, cx: &mut App| {
        move_with(None, position, window, cx);
    };
    let press_at = |position, window: &mut Window, cx: &mut App| {
        move_to(position, window, cx);
        let event = MouseDownEvent {
            button: MouseButton::Left,
            position,
            modifiers,
            click_count: 1,
            first_mouse: false,
        };
        window.dispatch_event(PlatformInput::MouseDown(event), cx);
    };
    match step {
        Step::Wait(_) => {}
        Step::Hover(name) => {
            let position = point_in(name, 0.5, cx);
            move_to(position, window, cx);
        }
        Step::HoverAt(name, fraction) => {
            let position = point_in(name, fraction, cx);
            move_to(position, window, cx);
        }
        Step::Press(name) => {
            let position = point_in(name, 0.5, cx);
            press_at(position, window, cx);
        }
        Step::PressAt(name, fraction) => {
            let position = point_in(name, fraction, cx);
            press_at(position, window, cx);
        }
        Step::DragTo(name, fraction) => {
            let position = point_in(name, fraction, cx);
            move_with(Some(MouseButton::Left), position, window, cx);
        }
        Step::Release => {
            let event = MouseUpEvent {
                button: MouseButton::Left,
                position: window.mouse_position(),
                modifiers,
                click_count: 1,
            };
            window.dispatch_event(PlatformInput::MouseUp(event), cx);
        }
        Step::Leave => move_to(point(px(-1.), px(-1.)), window, cx),
        Step::Scroll(name, delta_y) => {
            let position = point_in(name, 0.5, cx);
            let event = ScrollEvent {
                position,
                delta: ScrollDelta::Pixels(point(px(0.), px(delta_y))),
                ..Default::default()
            };
            window.dispatch_event(PlatformInput::Scroll(event), cx);
        }
        Step::Capture(name) => {
            cx.default_global::<Captured>().0 = Some(name);
            // The name is drawn by the window's root view.
            window.refresh();
            crate::capture::snapshot(Some(name), window, cx);
        }
        Step::Key(key) => {
            let keystroke = Keystroke::parse(key).expect("demo keys are valid keystrokes");
            let down = KeyDownEvent {
                keystroke: keystroke.clone(),
                is_held: false,
                prefer_character_input: false,
            };
            window.dispatch_event(PlatformInput::KeyDown(down), cx);
            window.dispatch_event(PlatformInput::KeyUp(KeyUpEvent { keystroke }), cx);
        }
    }
}
