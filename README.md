# bluebabel-ui

A component library for GPUI applications. It follows the shape and motion of the Material 3 Expressive guidelines and uses a monochrome scheme of neutral colour roles. Behaviour such as focus, keyboard operation and accessibility roles comes from [gpui-base](https://github.com/longbridge/gpui-kit); this library owns appearance.

## Crates

| Crate | Role |
|---|---|
| `bluebabel-ui-tokens` | Design tokens for colour roles, shape, typography and motion. Plain data with no GPUI dependency. |
| `bluebabel-ui` | Exposes the tokens to GPUI as a global theme and holds the components built on it. |
| `bluebabel-ui-gallery` | An executable that shows the components in one window. |

The tokens define colour roles for light and dark appearance, a corner radius scale of 12, 20, 28 and 36 px, a spacing scale on a 4 px grid, control sizes and state treatment, the geometry of surfaces, connected segments, the switch, the slider, the battery readout and overlay scrollbars, and the Material 3 Expressive spring values. Springs for position and size may overshoot their target and return; springs for colour and opacity never pass it.

## Using the library

Use a path dependency for a local checkout or a Git dependency pinned to a commit. The path below is relative to the application's `Cargo.toml`. The GPUI and gpui-base versions match the library's workspace.

```toml
[dependencies]
bluebabel-ui = { path = "../bluebabel-ui/crates/ui" }
gpui = "=0.3.0"
gpui-base = "=1.1.0"
```

At startup it initialises gpui-base and installs a theme, and it opens each window with a `gpui_base::Root` around its own root view:

```rust
use bluebabel_ui::prelude::*;
use gpui::*;

fn start(cx: &mut App) {
    gpui_base::init(cx);
    bluebabel_ui::init(cx.window_appearance(), cx);
    cx.open_window(WindowOptions::default(), |window, cx| {
        let headset = cx.new(|cx| Headset::new(window, cx));
        cx.new(|cx| gpui_base::Root::new(headset, window, cx))
    })
    .detach_and_log_err(cx);
}
```

gpui-base binds Tab and Shift-Tab and `Root` handles them, so both are needed for keyboard traversal. Tab moves focus from the focused element to the next control. When nothing has focus, Tab goes to the first and Shift-Tab to the last, so no initial focus is needed. `Theme::set_appearance` follows a change of the system appearance, and `Theme::set` installs tokens other than the defaults; both redraw every open window.

The id of a component such as `Button`, `ButtonGroup`, `Switch`, `Slider` or `Battery` must be unique within its id scope: components with the same id share their focus and animation state.

## Components

| Name | Role |
|---|---|
| `Text` | A string set in the heading, title, body or label role. Tracking is −0.04 em for a string that contains Hangul and −0.4 px otherwise. The text stays on one line, ends with an ellipsis, or wraps. |
| `Surface` | A container set apart by tone and rounded corners: an island on the window background, a group inside an island, or a surface floating over other content. Surfaces cast no shadow. |
| `ScrollArea` | A vertically scrolling viewport with a slim overlay thumb along its trailing edge. The thumb appears while scrolling or when hovering the trailing edge, widens and strengthens when hovered or dragged, fades out when idle, and stays absent without overflow. Padding scrolls with the content, and top and bottom track insets keep the thumb clear of overlays or rounded corners. |
| `Button` | A push button with filled, tonal and text emphasis. The area that responds to the pointer is at least 44 px even when the visible container is smaller. |
| `ButtonGroup` | Connected segments of which one is selected, side by side or, for a narrow container, in rows of a set number of columns. The selected segment inverts the surface and is fully rounded; the others turn small corners towards their neighbours. It is a radio group: one tab stop, with the arrow keys, Home and End asking for another segment. |
| `Switch` | A setting that is on or off, with an optional label that is part of the control. The thumb travels on a spring that keeps its velocity when the value changes again mid-way. |
| `Slider` | A value chosen along a range, continuous or in steps, with optional stops and a value label in tabular numerals. A dot marks the end of the range. The handle stands at the value without easing; it reports every change while it is dragged and a commit when it is released. |
| `Battery` | A display of one battery: its level as a number over a bar, with distinct treatments for charging, low, unknown and a level kept from an earlier connection. `BatteryRow` sets several side by side in equal columns. |
| `ListItem`, `SettingRow` | Place a label and supporting text beside a leading or trailing element. A settings row pairs a label with a control and can stack them in narrow layouts. |
| `Popover`, `Select` | Open a panel beside its trigger. A select uses labelled options, reports the chosen value and supports keyboard navigation. |
| `Menu`, `SplitButton`, `Toolbar` | Group commands, attach alternatives to a primary action and move focus between related controls with the arrow keys. |
| `SearchField`, `FilterChip` | Edit a query with a caller-owned `SearchState` and combine independent toggle filters. |
| `VirtualList` | Render visible rows of equal height. Scroll with a pointer or focus the list and use the arrow keys, Page Up, Page Down, Home or End. |
| `LoadingIndicator`, `Tooltip` | Indicate an operation of unknown duration and explain a control on hover or keyboard focus. |
| `Snackbar`, `ConfirmDialog` | Announce an outcome in its window, offer an optional action such as Undo, or ask for confirmation and return focus to the launcher. |

The caller owns selections and setting values. `SearchState` retains the query, selection and editing history. Menus and popovers manage opening, dismissal and keyboard focus.

```rust
use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui::*;

fn connection(cx: &mut Context<Headset>) -> impl IntoElement {
    Surface::new()
        .flex()
        .flex_col()
        .gap(cx.theme().space(Space::Medium))
        .child(Text::title("Headset 01"))
        .child(Text::body("Connected").muted())
        .child(
            Button::new("disconnect")
                .label("Disconnect")
                .variant(ButtonVariant::Filled)
                .on_click(cx.listener(|headset, _, _, cx| headset.disconnect(cx))),
        )
}
```

GPUI also exports `Menu`, `MenuItem`, `Surface` and `Text`. When using both glob imports, explicitly import each of those names that the module uses, as the example does for `Surface` and `Text`.

A choice and a setting follow the same pattern. The view keeps the value, and the handler receives the value the user asked for:

```rust
fn noise_control(&self, cx: &mut Context<Headset>) -> impl IntoElement {
    ButtonGroup::new("noise-control")
        .accessibility_label("Noise control")
        .segment(Segment::new(Mode::Off, "Off"))
        .segment(Segment::new(Mode::NoiseCancelling, "Noise cancelling"))
        .segment(Segment::new(Mode::Ambient, "Ambient"))
        .segment(Segment::new(Mode::Adaptive, "Adaptive").selectable(false))
        .selected(self.mode)
        .full_width()
        .on_change(cx.listener(|headset, mode, _, cx| headset.set_mode(*mode, cx)))
}

fn auto_pause(&self, cx: &mut Context<Headset>) -> impl IntoElement {
    Switch::new("auto-pause")
        .label("Pause when a headphone is removed")
        .checked(self.auto_pause)
        .full_width()
        .on_change(cx.listener(|headset, on, _, cx| headset.set_auto_pause(*on, cx)))
}
```

A slider separates what it shows from what it settles on. `on_change` is called for every position while the handle is dragged and `on_commit` once when it is released, or after each keyboard step, so a device is written to once per gesture. The commit carries the value last passed to `on_change`; a view that declines or adjusts requests writes the value it kept instead:

```rust
fn ambient_level(&self, cx: &mut Context<Headset>) -> impl IntoElement {
    Slider::new("ambient-level")
        .accessibility_label("Ambient sound level")
        .range(0.0..=20.0)
        .step(1.0)
        .stops()
        .value(self.ambient_level)
        .value_label(|level| format!("{level:.0}"))
        .on_change(cx.listener(|headset, level, _, cx| headset.show_ambient_level(*level, cx)))
        .on_commit(cx.listener(|headset, level, _, cx| headset.write_ambient_level(*level, cx)))
}

fn batteries(&self) -> impl IntoElement {
    BatteryRow::new()
        .battery(Battery::new("left").label("Left").level(self.left.level))
        .battery(Battery::new("right").label("Right").level(self.right.level))
        .battery(
            Battery::new("case")
                .label("Case")
                .level(self.case.level)
                .charging(self.case.charging),
        )
}
```

The slider's track runs from edge to edge of its box, and its handle stops short of each end by the same distance, so the focus outline of a handle at either end stays inside the edges the slider shares with the controls around it. Sliders stacked in a column end their tracks together when their value labels are given one width with `value_label_width`. A battery level is `None` while it is not known, which is shown as a dash and never as zero; `BatteryResolution` keeps a level that a device reports in tens or in a few buckets from being written with more precision than it has.

A segment that is not selectable stands for a value the application can report but not set. It is shown as selected while it is the current value; once the user chooses another segment it is dimmed and cannot be chosen again. Arrow keys stop at the ends of a group instead of wrapping around, because choosing a segment takes effect at once. An arrow key moves focus to the segment it asks for straight away; the segment is drawn selected when the view passes its value back. In a group whose segments come and go while it is shown, give each segment an `id`, so that focus stays with the option and not with its position.

Controls that fill their container on request have `full_width()`; a slider and a battery row always fill it. The keyboard focus outline is painted up to 6 px outside a control's box without taking space, so a container that clips its content leaves that much room around the controls at its edge.

`Text` paints its glyphs itself, so its text cannot be selected. Text inside a control is announced by the control as its accessible name; standalone text is exposed to assistive technology once it is given an `id`, as a heading in the heading role and as a label otherwise. A slider has no text of its own and takes its name from `accessibility_label`; the text of its value label is exposed beside it. A control rendered without a name panics in a debug build.

Each battery exposes a read-only meter with a range of 0 to 100. For example, a meter named "Left battery" can report "12 percent, low". An unknown level has a text description and no numeric value. Use `accessibility_label` to localize the name and `describe` to format the reading in the same language.

Motion follows the system's reduced-motion setting: when it is on, every change takes its final state immediately. gpui-base reads the setting when it initialises. On macOS and Windows a change made while the application runs is picked up by calling `gpui_base::apply_system_reduce_motion`, which an application that stays open for long does when it shows a window or popover.

## Running

```bash
cargo run
```

The gallery window opens in the system's light or dark appearance. Text is set in [Pretendard](https://github.com/orioncactus/pretendard), which must be installed on the system.

Open **Quick controls** to try the components together with simulated headphones or earbuds.

```bash
cargo run -- --page quick_controls
```

Choose **Headset 01** or **Earbuds 01** to see their battery readings and available noise modes. **Travel headset** starts disconnected and has no battery reading. With delayed responses enabled, request a mode change and disconnect before the reply arrives. The sample keeps its last confirmed mode. Switching devices preserves each device’s connection and confirmed mode.

To replay a delayed confirmation, an interrupted request, and a keyboard mode change on the earbuds:

```bash
cargo run -- --page quick_controls --demo
```

Open **Diagnostics** to search 240 synthetic trace events, combine category filters and copy the matching rows in display order. The default report omits sample device IDs. Choose **Copy with sample IDs…** in the report menu to include them after confirmation.

Open **Feedback** to back up a sample listening preset, cancel or confirm deletion, and restore it with Undo. All device and preset state lives in the gallery process.

```bash
cargo run -- --page diagnostics --demo
cargo run -- --page feedback --demo
```

The gallery takes these options:

| Option | Effect |
|---|---|
| `--page <name>` | Opens the named page: `text`, `surface`, `scroll_area`, `button`, `button_group`, `switch`, `slider`, `battery`, `quick_controls`, `diagnostics` or `feedback`. |
| `--appearance light\|dark` | Uses the given appearance instead of following the system. |
| `--exit-after <seconds>` | Quits after the given time. |
| `--demo` | Plays the page's scripted input, which shows hover, press, keyboard focus, selection changes, quick toggles and drags without touching the window. |
| `--capture <file.png>` | Saves what the window shows as a PNG: once when `--exit-after` ends, and as `<file>-<step>.png` at each capture step of `--demo`. |

`--capture` renders the frame to a texture inside the process instead of reading the screen, so it works while the window is covered or the session is locked. The renderer entry point it uses belongs to GPUI's test support, which the `capture` feature turns on:

```bash
cargo run --features capture -- --page button --appearance dark --demo --exit-after 18 --capture button.png
```

Run the tests with:

```bash
cargo test --workspace
```

## GPUI version

GPUI is the `gpui` crate on crates.io, developed at https://github.com/zed-industries/gpui. Because GPUI is before 1.0, releases may change its API, and every `gpui-kit` and `gpui-base` release requires exactly one GPUI version. The workspace `Cargo.toml` therefore names `gpui`, `gpui-base` and `gpui-kit` with exact versions that belong together. Change these entries together when moving to a later version. An application that uses the library names the same versions of `gpui` and `gpui-base`.

## License

Distributed under the [Apache License 2.0](LICENSE). Material Design is a trademark of Google LLC; this project is not affiliated with Google.
