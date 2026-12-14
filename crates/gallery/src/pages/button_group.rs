//! The Button group page: selection, states, widths and a narrow popover.

use bluebabel_ui::prelude::*;
use bluebabel_ui::{Surface, Text};
use gpui_kit::*;

use crate::{
    demo::{self, Step},
    scaffold,
};

pub fn build(cx: &mut App) -> AnyView {
    cx.new(|_| Page {
        english: Mode::Off,
        korean: Mode::NoiseCancelling,
        preset: 1,
        partly_disabled: Mode::Off,
        reported: Mode::Adaptive,
        side: 0,
        content: Mode::NoiseCancelling,
        equal: Mode::NoiseCancelling,
        level: 2,
        popover: Mode::Ambient,
        popover_korean: Mode::Off,
        answered: Mode::Off,
    })
    .into()
}

/// Hover, press, a pointer selection caught while it travels, keyboard
/// selection with its focus outline, and leaving a value that cannot be
/// chosen again.
pub fn demo() -> Vec<Step> {
    // Centres of the second and third segment of the English group, as
    // fractions of its width.
    let (noise_cancelling, ambient) = (0.44, 0.85);
    let hold = Step::Wait(1200);
    let mid_flight = Step::Wait(70);
    vec![
        Step::Wait(900),
        Step::HoverAt("english", noise_cancelling),
        hold,
        Step::Capture("hover"),
        Step::PressAt("english", noise_cancelling),
        hold,
        Step::Capture("pressed"),
        Step::Release,
        mid_flight,
        Step::Capture("selecting"),
        hold,
        Step::Capture("selected"),
        Step::Leave,
        // The press left focus on the selected segment; the arrow keys move
        // selection and focus together from there.
        Step::Key("right"),
        mid_flight,
        Step::Capture("key-selecting"),
        hold,
        Step::Capture("focus-last"),
        Step::Key("left"),
        hold,
        Step::Capture("focus-middle"),
        Step::Key("home"),
        hold,
        Step::Capture("focus-first"),
        // The second choice arrives while the first is still travelling.
        Step::PressAt("english", ambient),
        Step::Release,
        Step::Wait(90),
        Step::PressAt("english", noise_cancelling),
        Step::Release,
        mid_flight,
        Step::Capture("retargeted"),
        // Adaptive is selected but not selectable: once another mode is
        // chosen it cannot be chosen again.
        Step::PressAt("reported", 0.1),
        Step::Release,
        Step::Leave,
        hold,
        Step::Capture("reported-left"),
        // A change that is applied late: the key moves focus at once, and
        // the focused segment waits beside the one still selected.
        Step::PressAt("answered", 0.08),
        Step::Release,
        Step::Leave,
        Step::Key("right"),
        Step::Wait(400),
        Step::Capture("focus-beside-selected"),
        Step::Wait(ANSWER_DELAY_MS + 600),
        Step::Capture("focus-answered"),
    ]
}

/// How long the group that stands for a device takes to apply a change.
const ANSWER_DELAY_MS: u64 = 1500;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Off,
    NoiseCancelling,
    Ambient,
    Adaptive,
}

impl Mode {
    fn english(self) -> &'static str {
        match self {
            Mode::Off => "Off",
            Mode::NoiseCancelling => "Noise cancelling",
            Mode::Ambient => "Ambient",
            Mode::Adaptive => "Adaptive",
        }
    }

    fn korean(self) -> &'static str {
        match self {
            Mode::Off => "끔",
            Mode::NoiseCancelling => "노이즈 캔슬링",
            Mode::Ambient => "주변 소리",
            Mode::Adaptive => "적응형",
        }
    }
}

const MODES: [Mode; 3] = [Mode::Off, Mode::NoiseCancelling, Mode::Ambient];

fn english_modes() -> impl Iterator<Item = Segment<Mode>> {
    MODES.into_iter().map(|mode| Segment::new(mode, mode.english()))
}

fn korean_modes() -> impl Iterator<Item = Segment<Mode>> {
    MODES.into_iter().map(|mode| Segment::new(mode, mode.korean()))
}

/// Segments whose value is their position, for samples that are about
/// layout and not about what is chosen.
fn numbered<const N: usize>(labels: [&'static str; N]) -> impl Iterator<Item = Segment<usize>> {
    labels.into_iter().enumerate().map(|(index, label)| Segment::new(index, label))
}

struct Page {
    english: Mode,
    korean: Mode,
    preset: usize,
    partly_disabled: Mode,
    reported: Mode,
    side: usize,
    content: Mode,
    equal: Mode,
    level: usize,
    popover: Mode,
    popover_korean: Mode,
    /// The selection of the group whose changes take effect after a delay.
    answered: Mode,
}

impl Page {
    /// A change handler that stores the chosen value in one field.
    fn choose<T: Copy + 'static>(
        field: fn(&mut Page) -> &mut T,
        cx: &mut Context<Self>,
    ) -> impl Fn(&T, &mut Window, &mut App) + 'static {
        cx.listener(move |page, value: &T, _, cx| {
            *field(page) = *value;
            cx.notify();
        })
    }
}

impl Render for Page {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = *cx.theme();
        scaffold::page(
            "Button group",
            "One choice out of a few. The selected segment inverts the surface and is fully rounded; the others turn small corners towards their neighbours.",
            cx,
        )
        .child(self.selection(cx))
        .child(self.states(cx))
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::Medium))
                .child(self.widths(cx).flex_1().min_w_0())
                .child(self.popover(cx)),
        )
    }
}

impl Page {
    fn selection(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        scaffold::section("Selection", cx).child(
            div()
                .flex()
                .items_start()
                .gap(theme.space(Space::ExtraLarge))
                .child(scaffold::sample(
                    "English",
                    demo::target(
                        "english",
                        ButtonGroup::new("english")
                            .accessibility_label("Noise control")
                            .segments(english_modes())
                            .selected(self.english)
                            .on_change(Self::choose(|page| &mut page.english, cx)),
                    ),
                    cx,
                ))
                .child(scaffold::sample(
                    "한국어",
                    ButtonGroup::new("korean")
                        .accessibility_label("소음 제어")
                        .segments(korean_modes())
                        .selected(self.korean)
                        .on_change(Self::choose(|page| &mut page.korean, cx)),
                    cx,
                )),
        )
    }

    fn states(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let row = || div().flex().items_start().gap(theme.space(Space::ExtraLarge));
        scaffold::section("States", cx)
            .child(
                row()
                    .child(scaffold::sample(
                        "Noise cancelling is disabled",
                        ButtonGroup::new("partly-disabled")
                            .segments(MODES.into_iter().map(|mode| {
                                Segment::new(mode, mode.english())
                                    .disabled(mode == Mode::NoiseCancelling)
                            }))
                            .selected(self.partly_disabled)
                            .on_change(Self::choose(|page| &mut page.partly_disabled, cx)),
                        cx,
                    ))
                    .child(scaffold::sample(
                        "The whole group is disabled",
                        ButtonGroup::new("disabled")
                            .segments(korean_modes())
                            .selected(Mode::Ambient)
                            .disabled(true),
                        cx,
                    )),
            )
            .child(
                row()
                    .child(scaffold::sample(
                        "Adaptive is reported by the device and cannot be chosen",
                        demo::target(
                            "reported",
                            ButtonGroup::new("reported")
                                .segments(english_modes())
                                .segment(
                                    Segment::new(Mode::Adaptive, Mode::Adaptive.english())
                                        .selectable(false),
                                )
                                .selected(self.reported)
                                .on_change(Self::choose(|page| &mut page.reported, cx)),
                        ),
                        cx,
                    ))
                    .child(scaffold::sample(
                        "A leading element",
                        ButtonGroup::new("preset")
                            .segment(Segment::new(0, "Bass"))
                            .segment(Segment::new(1, "Vocal"))
                            .segment(Segment::new(2, "사용자 설정").icon(scaffold::plus_icon()))
                            .selected(self.preset)
                            .on_change(Self::choose(|page| &mut page.preset, cx)),
                        cx,
                    )),
            )
    }

    fn widths(&self, cx: &mut Context<Self>) -> Surface {
        let gap = cx.theme().space(Space::ExtraSmall);
        // Unlike `scaffold::sample`, the sample spans the section, so that
        // a group which fills its container has a width to fill.
        let full_width = |caption: &'static str, group: AnyElement| {
            div().flex().flex_col().gap(gap).child(group).child(Text::label(caption).muted())
        };
        scaffold::section("Filling the width", cx)
            .child(full_width(
                "Two segments of equal width",
                ButtonGroup::new("side")
                    .segments(numbered(["Left", "Right"]))
                    .selected(self.side)
                    .segment_width(SegmentWidth::Equal)
                    .full_width()
                    .on_change(Self::choose(|page| &mut page.side, cx))
                    .into_any_element(),
            ))
            .child(full_width(
                "Three sized by their content, sharing the spare width",
                ButtonGroup::new("content")
                    .segments(english_modes())
                    .selected(self.content)
                    .full_width()
                    .on_change(Self::choose(|page| &mut page.content, cx))
                    .into_any_element(),
            ))
            .child(full_width(
                "Three of equal width: a label that does not fit is cut short",
                ButtonGroup::new("equal")
                    .segments(english_modes())
                    .selected(self.equal)
                    .segment_width(SegmentWidth::Equal)
                    .full_width()
                    .on_change(Self::choose(|page| &mut page.equal, cx))
                    .into_any_element(),
            ))
            .child(full_width(
                "Five compact segments of equal width",
                ButtonGroup::new("level")
                    .segments(numbered(["Off", "Low", "Mid", "High", "Max"]))
                    .selected(self.level)
                    .size(ControlSize::Compact)
                    .segment_width(SegmentWidth::Equal)
                    .full_width()
                    .on_change(Self::choose(|page| &mut page.level, cx))
                    .into_any_element(),
            ))
    }

    fn popover(&self, cx: &mut Context<Self>) -> Surface {
        let theme = *cx.theme();
        let setting = |name: &'static str, group: ButtonGroup<Mode>| {
            div()
                .flex()
                .flex_col()
                .child(Text::label(name).muted())
                .child(group.accessibility_label(name).size(ControlSize::Compact).full_width())
        };
        Surface::floating()
            .flex()
            .flex_col()
            .flex_none()
            .w(px(312.))
            .gap(theme.space(Space::Small))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .child(Text::title("Headset 01").truncate())
                    .child(Text::label("Connected · 연결됨").muted()),
            )
            // Four labels do not fit side by side at this width.
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(theme.space(Space::ExtraSmall))
                    .child(Text::label("Noise control").muted())
                    .child(
                        ButtonGroup::new("popover")
                            .accessibility_label("Noise control")
                            .segments(
                                [Mode::Off, Mode::NoiseCancelling, Mode::Ambient, Mode::Adaptive]
                                    .map(|mode| Segment::new(mode, mode.english())),
                            )
                            .selected(self.popover)
                            .columns(2)
                            .full_width()
                            .on_change(Self::choose(|page| &mut page.popover, cx)),
                    ),
            )
            .child(setting(
                "소음 제어",
                ButtonGroup::new("popover-korean")
                    .segments(korean_modes())
                    .selected(self.popover_korean)
                    .on_change(Self::choose(|page| &mut page.popover_korean, cx)),
            ))
            .child(demo::target(
                "answered",
                setting(
                    "Applied when the device answers",
                    ButtonGroup::new("popover-answered")
                        .segments(english_modes())
                        .selected(self.answered)
                        .on_change(cx.listener(|_, mode: &Mode, _, cx| {
                            let mode = *mode;
                            cx.spawn(async move |page, cx| {
                                let delay = std::time::Duration::from_millis(ANSWER_DELAY_MS);
                                cx.background_executor().timer(delay).await;
                                page.update(cx, |page, cx| {
                                    page.answered = mode;
                                    cx.notify();
                                })
                                .ok();
                            })
                            .detach();
                        })),
                ),
            ))
    }
}
