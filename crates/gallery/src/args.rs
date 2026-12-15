//! Command-line arguments.

use std::path::PathBuf;

use bluebabel_ui::Appearance;

use crate::pages::Page;

pub const USAGE: &str = "\
usage: bluebabel-ui-gallery [options]

  --page <name>             page to open: text, surface, scroll_area, button,
                            button_group, switch, slider, battery, quick_controls,
                            diagnostics, feedback (default: text)
  --appearance light|dark   fix the appearance instead of following the system
  --exit-after <seconds>    quit after this long
  --demo                    play the page's scripted input
  --capture <file.png>      save the window as it is when --exit-after ends, and
                            as <file>-<step>.png at each capture step of --demo";

#[derive(Clone, Debug, PartialEq)]
pub struct Args {
    pub page: Page,
    /// `None` follows the system.
    pub appearance: Option<Appearance>,
    pub exit_after: Option<f32>,
    pub demo: bool,
    pub capture: Option<PathBuf>,
}

impl Args {
    pub fn parse(args: impl IntoIterator<Item = String>) -> Result<Args, String> {
        let mut parsed = Args {
            page: Page::Text,
            appearance: None,
            exit_after: None,
            demo: false,
            capture: None,
        };
        let mut args = args.into_iter();
        while let Some(flag) = args.next() {
            let mut value = || args.next().ok_or_else(|| format!("{flag} needs a value"));
            match flag.as_str() {
                "--page" => {
                    let name = value()?;
                    parsed.page =
                        Page::from_name(&name).ok_or_else(|| format!("unknown page: {name}"))?;
                }
                "--appearance" => {
                    parsed.appearance = Some(match value()?.as_str() {
                        "light" => Appearance::Light,
                        "dark" => Appearance::Dark,
                        other => return Err(format!("unknown appearance: {other}")),
                    });
                }
                "--exit-after" => {
                    let text = value()?;
                    let seconds = text.parse::<f32>().ok().filter(|s| s.is_finite() && *s > 0.0);
                    parsed.exit_after =
                        Some(seconds.ok_or_else(|| format!("not a positive duration: {text}"))?);
                }
                "--demo" => parsed.demo = true,
                "--capture" => parsed.capture = Some(PathBuf::from(value()?)),
                other => return Err(format!("unknown argument: {other}")),
            }
        }
        Ok(parsed)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn parse(args: &[&str]) -> Result<Args, String> {
        Args::parse(args.iter().map(|arg| arg.to_string()))
    }

    #[test]
    fn defaults_open_the_first_page_and_follow_the_system() {
        assert_eq!(
            parse(&[]),
            Ok(Args {
                page: Page::Text,
                appearance: None,
                exit_after: None,
                demo: false,
                capture: None,
            })
        );
    }

    #[test]
    fn every_flag_is_read() {
        assert_eq!(
            parse(&[
                "--page",
                "button",
                "--appearance",
                "dark",
                "--exit-after",
                "2.5",
                "--demo",
                "--capture",
                "out/button.png",
            ]),
            Ok(Args {
                page: Page::Button,
                appearance: Some(Appearance::Dark),
                exit_after: Some(2.5),
                demo: true,
                capture: Some(PathBuf::from("out/button.png")),
            })
        );
    }

    #[test]
    fn every_page_is_reachable_by_its_name() {
        for page in Page::ALL {
            assert_eq!(parse(&["--page", page.name()]).map(|args| args.page), Ok(page));
        }
    }

    #[test]
    fn mistakes_are_reported() {
        assert!(parse(&["--page"]).is_err());
        assert!(parse(&["--page", "missing"]).is_err());
        assert!(parse(&["--appearance", "sepia"]).is_err());
        assert!(parse(&["--exit-after", "soon"]).is_err());
        assert!(parse(&["--exit-after", "-1"]).is_err());
        assert!(parse(&["--capture"]).is_err());
        assert!(parse(&["--verbose"]).is_err());
    }
}
