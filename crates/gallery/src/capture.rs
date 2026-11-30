//! Saving the window as a PNG, for `--capture`.
//!
//! The frame is rendered to a texture inside the process instead of being
//! read back from the screen, so an image can be taken while the window is
//! hidden, the display is asleep or the session is locked, and without
//! screen-recording permission. The renderer entry point for this is part of
//! GPUI's test support, which the `capture` cargo feature enables; a gallery
//! built without the feature rejects the flag.

use std::path::{Path, PathBuf};

use gpui_kit::*;

/// Where `--capture` writes.
struct Destination(PathBuf);

impl Global for Destination {}

/// Turns capturing on for `window`, writing to `path` and to files named
/// after it.
#[cfg(feature = "capture")]
pub fn enable(path: PathBuf, window: AnyWindowHandle, cx: &mut App) -> Result<(), String> {
    cx.set_global(Destination(path));
    // A window that is not being displayed receives no frame callbacks, so
    // nothing would advance its springs. Deliver frames at display rate
    // regardless; on a visible window this only adds redundant draws.
    cx.spawn(async move |cx| {
        loop {
            cx.background_executor().timer(std::time::Duration::from_millis(16)).await;
            let alive = window.update(cx, |_, window, cx| {
                window.simulate_next_frame(cx);
                window.draw(cx).clear(cx);
            });
            if alive.is_err() {
                break;
            }
        }
    })
    .detach();
    Ok(())
}

#[cfg(not(feature = "capture"))]
pub fn enable(_: PathBuf, _: AnyWindowHandle, _: &mut App) -> Result<(), String> {
    Err("--capture needs a gallery built with `--features capture`".into())
}

/// Saves the window to the capture path, or to `<stem>-<name>.<extension>`
/// beside it when the image has a name. Does nothing unless capturing is on.
pub fn snapshot(name: Option<&str>, window: &mut Window, cx: &mut App) {
    let Some(Destination(base)) = cx.try_global::<Destination>() else {
        return;
    };
    let path = named(base, name);
    match save(&path, window, cx) {
        Ok(()) => println!("captured {}", path.display()),
        Err(error) => eprintln!("could not capture {}: {error}", path.display()),
    }
}

fn named(base: &Path, name: Option<&str>) -> PathBuf {
    let Some(name) = name else {
        return base.to_path_buf();
    };
    let stem = base.file_stem().unwrap_or_default().to_string_lossy();
    let extension = base.extension().unwrap_or_default().to_string_lossy();
    base.with_file_name(format!("{stem}-{name}.{extension}"))
}

#[cfg(feature = "capture")]
fn save(path: &Path, window: &mut Window, cx: &mut App) -> Result<(), String> {
    window.draw(cx).clear(cx);
    let image = window.render_to_image().map_err(|error| error.to_string())?;
    image.save(path).map_err(|error| error.to_string())
}

#[cfg(not(feature = "capture"))]
fn save(_: &Path, _: &mut Window, _: &mut App) -> Result<(), String> {
    Err("built without the `capture` feature".into())
}

#[cfg(test)]
mod tests {
    // Named imports only: with GPUI's test support enabled, the `gpui_kit`
    // glob in the parent module carries GPUI's own `test` attribute, which
    // would shadow the standard one.
    use super::named;
    use std::path::Path;

    #[test]
    fn named_images_sit_beside_the_capture_path() {
        let base = Path::new("/shots/button-light.png");
        assert_eq!(named(base, None), base);
        assert_eq!(named(base, Some("hover")), Path::new("/shots/button-light-hover.png"));
    }
}
