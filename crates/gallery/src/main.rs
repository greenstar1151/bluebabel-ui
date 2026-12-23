//! A window that shows every bluebabel-ui component.
//!
//! ```text
//! bluebabel-ui-gallery [--page <name>] [--appearance light|dark]
//!                      [--exit-after <seconds>] [--demo] [--capture <file.png>]
//! ```
//!
//! `--demo` plays the selected page's scripted input, so that hover, press
//! and keyboard focus can be observed without touching the window.
//! `--capture` saves what the window shows; see [`capture`].

mod args;
mod capture;
mod demo;
mod pages;
mod scaffold;
mod shell;

use std::time::Duration;

use bluebabel_ui::Appearance;
use gpui_kit::*;

use crate::{args::Args, shell::Shell};

fn main() {
    let args = match Args::parse(std::env::args().skip(1)) {
        Ok(args) => args,
        Err(message) => {
            eprintln!("{message}\n\n{}", args::USAGE);
            std::process::exit(2);
        }
    };

    gpui_kit::application().run(move |cx| {
        gpui_kit::init(cx);
        let appearance = args.appearance.unwrap_or(Appearance::from(cx.window_appearance()));
        bluebabel_ui::init(appearance, cx);

        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(Bounds::centered(
                None,
                size(px(960.), px(940.)),
                cx,
            ))),
            titlebar: Some(TitlebarOptions {
                title: Some("bluebabel-ui".into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        let follow_system = args.appearance.is_none();
        cx.on_window_closed(|cx, _| {
            if cx.windows().is_empty() {
                cx.quit();
            }
        })
        .detach();
        let opened = gpui_kit::open_window(options, cx, move |window, cx| {
            cx.new(|cx| Shell::new(args.page, follow_system, window, cx))
        });
        cx.spawn(async move |cx| {
            let (window, _) = opened.await.expect("failed to open the gallery window");
            cx.update(|cx| start(window, args, cx));
        })
        .detach();
    });
}

/// Brings the opened window forward and starts what the arguments ask of it.
fn start(window: AnyWindowHandle, args: Args, cx: &mut App) {
    cx.activate(true);
    if let Some(path) = args.capture
        && let Err(message) = capture::enable(path, window, cx)
    {
        eprintln!("{message}");
        std::process::exit(2);
    }
    if args.demo {
        demo::play(window, args.page.demo(), cx);
    }
    if let Some(seconds) = args.exit_after {
        cx.spawn(async move |cx| {
            cx.background_executor().timer(Duration::from_secs_f32(seconds)).await;
            window.update(cx, |_, window, cx| capture::snapshot(None, window, cx)).ok();
            cx.update(|cx| cx.quit());
        })
        .detach();
    }
}
