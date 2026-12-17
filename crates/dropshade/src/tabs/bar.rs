//! The tab bar: one entry per tab with rename-in-place, close buttons and drag reordering.

use std::borrow::Cow;

use dropshade_term::metrics;
use iced::mouse::ScrollDelta;
use iced::widget::scrollable::{Direction, Scrollable, Scrollbar};
use iced::widget::text::Wrapping;
use iced::widget::{
    Column, Id, Row, Space, button, column, container, mouse_area, row, scrollable, text,
    text_input,
};
use iced::{Color, Element, Fill, Font, Length, Padding, Point};

use super::model::{Attention, Tab, TabId, Tabs};
use crate::theme::UiColors;

pub const RENAME_INPUT: &str = "tab-rename";
pub const TAB_STRIP: &str = "tab-strip";
pub const HORIZONTAL_HEIGHT: f32 = 38.0;
pub const VERTICAL_WIDTH: f32 = 200.0;
const MAX_TAB_WIDTH: f32 = 240.0;
const MIN_TAB_WIDTH: f32 = 128.0;
const VERTICAL_TAB_HEIGHT: f32 = 33.0;
const NEW_TAB_BUTTON_WIDTH: f32 = 32.0;
const NEW_TAB_BUTTON_HEIGHT: f32 = 21.0;
const WHEEL_LINE: f32 = 60.0;
const LABEL_SIZE: f32 = 13.0;
const ACCENT_THICKNESS: f32 = 2.0;
const SPACING: f32 = 4.0;
const CLOSE_LABEL: &str = "×";
const CLOSE_PADDING: f32 = 7.0;
const LABEL_PADDING_LEFT: f32 = 10.0;
const LABEL_PADDING_RIGHT: f32 = 6.0;
const VERTICAL_LABEL_PADDING_LEFT: f32 = 8.0;
const VERTICAL_LABEL_PADDING_RIGHT: f32 = 6.0;
const ELLIPSIS: &str = "…";
const ATTENTION_DOT: &str = "●";
const ATTENTION_DOT_SIZE: f32 = 8.0;
const RENAME_PLACEHOLDER: &str = "Tab name";
const RENAME_PADDING: f32 = 6.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum BarPosition {
    #[default]
    Top,
    Bottom,
    Left,
    Right,
}

/// How wide the tabs of a horizontal bar are.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TabSizing {
    /// Tabs share the bar equally.
    #[default]
    Fixed,
    /// Each tab is as wide as its label, up to the same maximum.
    Fit,
}

impl BarPosition {
    pub fn is_horizontal(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }
}

#[derive(Debug, Clone)]
pub enum TabMessage {
    New,
    Pressed(TabId),
    Entered(TabId),
    Exited(TabId),
    Released,
    RequestClose(TabId),
    StartRename(TabId),
    RenameInput(String),
    CommitRename,
    OpenMenu(TabId),
    /// Right-click on the bar outside the tabs: the terminal menu, for when the terminal's
    /// program keeps right-clicks to itself.
    OpenBarMenu,
    CloseMenu,
    MoveLeft(TabId),
    MoveRight(TabId),
    /// Pointer position over the bar, relative to the bar; anchors the context menu.
    PointerMoved(Point),
    Wheel(ScrollDelta),
    ConfirmClose,
    CancelClose,
}

/// Transient bar state owned by the application.
#[derive(Debug, Clone, Copy)]
pub struct BarState<'a> {
    pub position: BarPosition,
    pub hovered: Option<TabId>,
    pub renaming: Option<(TabId, &'a str)>,
    pub colors: UiColors,
    /// Width available to a horizontal bar, used to size the tabs.
    pub width: f32,
    /// Height available to a vertical bar.
    pub height: f32,
    pub sizing: TabSizing,
    /// Opacity of the bar's and the tabs' backgrounds; labels and the accent stay opaque.
    pub opacity: f32,
}

/// Where the tabs sit along the strip, which scrolls when they do not all fit.
#[derive(Debug, Clone, PartialEq)]
pub struct StripLayout {
    sizes: Vec<f32>,
    viewport: f32,
}

impl StripLayout {
    fn new(sizes: Vec<f32>, bar_length: f32, button_length: f32) -> Self {
        let viewport = (bar_length - 3.0 * SPACING - button_length).max(0.0);
        Self { sizes, viewport }
    }

    fn content(&self) -> f32 {
        let spaced: f32 = self.sizes.iter().map(|size| size + SPACING).sum();
        (spaced - SPACING).max(0.0)
    }

    fn visible(&self) -> f32 {
        self.content().min(self.viewport)
    }

    /// `offset` limited to how far the strip can scroll.
    pub fn clamped(&self, offset: f32) -> f32 {
        offset.clamp(0.0, (self.content() - self.viewport).max(0.0))
    }

    /// The offset nearest to `offset` that shows the tab at `index` in full, or its start when
    /// it is larger than the strip.
    pub fn revealing(&self, offset: f32, index: usize) -> f32 {
        let Some(&size) = self.sizes.get(index) else {
            return self.clamped(offset);
        };
        let start: f32 = self.sizes[..index].iter().map(|s| s + SPACING).sum();
        self.clamped(offset.max(start + size - self.viewport).min(start))
    }
}

pub fn strip_layout<T>(tabs: &Tabs<T>, state: BarState<'_>) -> StripLayout {
    if state.position.is_horizontal() {
        StripLayout::new(tab_widths(tabs, state), state.width, NEW_TAB_BUTTON_WIDTH)
    } else {
        StripLayout::new(
            vec![VERTICAL_TAB_HEIGHT; tabs.len()],
            state.height,
            NEW_TAB_BUTTON_HEIGHT,
        )
    }
}

/// How far a wheel or touchpad movement scrolls the strip, whichever way the bar runs.
pub fn wheel_pixels(delta: ScrollDelta) -> f32 {
    let (x, y, scale) = match delta {
        ScrollDelta::Lines { x, y } => (x, y, WHEEL_LINE),
        ScrollDelta::Pixels { x, y } => (x, y, 1.0),
    };
    -scale * if x.abs() > y.abs() { x } else { y }
}

/// Width of each tab in a horizontal bar: tabs share the space, between a readable minimum and a
/// comfortable maximum.
#[allow(clippy::cast_precision_loss)]
pub fn tab_width(bar_width: f32, count: usize) -> f32 {
    (available_width(bar_width, count) / count.max(1) as f32).clamp(MIN_TAB_WIDTH, MAX_TAB_WIDTH)
}

/// Widths for tabs that want `natural` widths: each gets what it wants within the limits, and
/// when the bar is too narrow the space is shared so short tabs keep their size and long tabs
/// split the rest equally.
#[allow(clippy::cast_precision_loss)]
pub fn fitted_widths(bar_width: f32, natural: &[f32]) -> Vec<f32> {
    let wanted: Vec<f32> = natural
        .iter()
        .map(|width| width.clamp(MIN_TAB_WIDTH, MAX_TAB_WIDTH))
        .collect();
    let mut order: Vec<usize> = (0..wanted.len()).collect();
    order.sort_by(|&a, &b| wanted[a].total_cmp(&wanted[b]));
    let mut remaining = available_width(bar_width, wanted.len());
    let mut widths = vec![0.0; wanted.len()];
    for (placed, &index) in order.iter().enumerate() {
        let share = remaining / (wanted.len() - placed) as f32;
        let width = wanted[index].min(share).max(MIN_TAB_WIDTH);
        widths[index] = width;
        remaining -= width;
    }
    widths
}

#[allow(clippy::cast_precision_loss)]
fn available_width(bar_width: f32, count: usize) -> f32 {
    let count = count.max(1) as f32;
    bar_width - 2.0 * SPACING - NEW_TAB_BUTTON_WIDTH - count * SPACING
}

/// Width a horizontal tab needs to show `label` in full, its attention dot and close button
/// included.
fn natural_width(label: &str, attention: Attention) -> f32 {
    (LABEL_PADDING_LEFT
        + attention_width(attention)
        + label_width(label)
        + SPACING
        + close_button_width()
        + LABEL_PADDING_RIGHT)
        .ceil()
        + 1.0
}

/// Room the attention dot takes in front of the label, spacing included.
fn attention_width(attention: Attention) -> f32 {
    if attention == Attention::None {
        0.0
    } else {
        metrics::text_width(ATTENTION_DOT, Font::DEFAULT, ATTENTION_DOT_SIZE) + SPACING
    }
}

fn label_width(label: &str) -> f32 {
    metrics::text_width(label, Font::DEFAULT, LABEL_SIZE)
}

fn close_button_width() -> f32 {
    metrics::text_width(CLOSE_LABEL, Font::DEFAULT, LABEL_SIZE + 3.0) + 2.0 * CLOSE_PADDING
}

/// Room left for the label of a tab that is `tab_width` wide.
fn label_room(position: BarPosition, tab_width: f32, attention: Attention) -> f32 {
    let padding = if position.is_horizontal() {
        LABEL_PADDING_LEFT + LABEL_PADDING_RIGHT
    } else {
        ACCENT_THICKNESS + VERTICAL_LABEL_PADDING_LEFT + VERTICAL_LABEL_PADDING_RIGHT
    };
    tab_width - padding - SPACING - close_button_width() - attention_width(attention)
}

/// `label` as is when it fits in `max_width`, otherwise its longest prefix that fits with an
/// ellipsis appended.
fn ellipsize(label: &str, max_width: f32) -> Cow<'_, str> {
    if label_width(label) <= max_width {
        return Cow::Borrowed(label);
    }
    let shortened = |end: usize| format!("{}{ELLIPSIS}", label[..end].trim_end());
    let ends: Vec<usize> = label.char_indices().map(|(index, _)| index).collect();
    let fitting = ends.partition_point(|&end| label_width(&shortened(end)) <= max_width);
    Cow::Owned(shortened(ends[fitting.saturating_sub(1)]))
}

fn tab_widths<T>(tabs: &Tabs<T>, state: BarState<'_>) -> Vec<f32> {
    match state.sizing {
        TabSizing::Fixed => vec![tab_width(state.width, tabs.len()); tabs.len()],
        TabSizing::Fit => {
            let natural: Vec<f32> = tabs
                .iter()
                .map(|tab| match state.renaming {
                    Some((id, draft)) if id == tab.id => {
                        let shown = if draft.is_empty() {
                            RENAME_PLACEHOLDER
                        } else {
                            draft
                        };
                        natural_width(shown, Attention::None) + 2.0 * RENAME_PADDING
                    }
                    _ => natural_width(tab.label(), tab.attention),
                })
                .collect();
            fitted_widths(state.width, &natural)
        }
    }
}

pub fn view<'a, T>(tabs: &'a Tabs<T>, state: BarState<'a>) -> Element<'a, TabMessage> {
    let active = tabs.active_id();
    let horizontal = state.position.is_horizontal();
    let layout = strip_layout(tabs, state);
    let visible = layout.visible();
    let entries = tabs.iter().zip(layout.sizes).map(|(tab, size)| {
        let width = if horizontal {
            size
        } else {
            VERTICAL_WIDTH - 2.0 * SPACING
        };
        entry(tab, Some(tab.id) == active, width, state)
    });
    let new_tab = icon_button("+", state.colors.muted, state.colors).on_press(TabMessage::New);

    let content: Element<'a, TabMessage> = if horizontal {
        let tabs = Row::with_children(entries).spacing(SPACING).height(Fill);
        row![
            strip(tabs, Direction::Horizontal(Scrollbar::hidden()))
                .width(visible)
                .height(HORIZONTAL_HEIGHT - 2.0 * SPACING),
            new_tab,
        ]
        .spacing(SPACING)
        .padding(SPACING)
        .height(Length::Fixed(HORIZONTAL_HEIGHT))
        .align_y(iced::Center)
        .into()
    } else {
        let tabs = Column::with_children(entries).spacing(SPACING);
        column![
            strip(tabs, Direction::Vertical(Scrollbar::hidden()))
                .width(Fill)
                .height(visible),
            new_tab.height(NEW_TAB_BUTTON_HEIGHT),
        ]
        .spacing(SPACING)
        .padding(SPACING)
        .width(Length::Fixed(VERTICAL_WIDTH))
        .into()
    };

    let bar = container(content).style(move |_| state.colors.bar_style(state.opacity));
    let bar = if state.position.is_horizontal() {
        bar.width(Fill)
    } else {
        bar.height(Fill)
    };
    mouse_area(bar)
        .on_move(TabMessage::PointerMoved)
        .on_right_press(TabMessage::OpenBarMenu)
        .into()
}

/// The scrolling part of the bar. The wheel is handled inside it because a horizontal scrollable
/// ignores a plain wheel's vertical movement.
fn strip<'a>(
    tabs: impl Into<Element<'a, TabMessage>>,
    direction: Direction,
) -> Scrollable<'a, TabMessage> {
    scrollable(mouse_area(tabs).on_scroll(TabMessage::Wheel))
        .direction(direction)
        .id(Id::new(TAB_STRIP))
}

fn entry<'a, T>(
    tab: &'a Tab<T>,
    active: bool,
    width: f32,
    state: BarState<'a>,
) -> Element<'a, TabMessage> {
    let colors = state.colors;
    let opacity = state.opacity;
    let hovered = state.hovered == Some(tab.id);
    let label: Element<'a, TabMessage> = match state.renaming {
        Some((id, draft)) if id == tab.id => text_input("Tab name", draft)
            .id(Id::new(RENAME_INPUT))
            .on_input(TabMessage::RenameInput)
            .on_submit(TabMessage::CommitRename)
            .size(LABEL_SIZE)
            .padding([2.0, RENAME_PADDING])
            .width(Fill)
            .into(),
        _ => {
            let room = label_room(state.position, width, tab.attention);
            let label = container(
                text(ellipsize(tab.label(), room))
                    .size(LABEL_SIZE)
                    .wrapping(Wrapping::None),
            )
            .width(Fill)
            .clip(true);
            match attention_dot(tab.attention, colors) {
                Some(dot) => row![dot, label]
                    .spacing(SPACING)
                    .align_y(iced::Center)
                    .into(),
                None => label.into(),
            }
        }
    };
    let close_color = if active || hovered {
        colors.muted
    } else {
        Color::TRANSPARENT
    };
    let close =
        icon_button(CLOSE_LABEL, close_color, colors).on_press(TabMessage::RequestClose(tab.id));
    let body = row![label, close].spacing(SPACING).align_y(iced::Center);

    let tab_box = container(with_accent(body.into(), active, state))
        .clip(true)
        .style(move |_| colors.tab_style(active, hovered, opacity));
    let tab_box = if state.position.is_horizontal() {
        tab_box.width(width).height(Fill)
    } else {
        tab_box.width(Fill).height(VERTICAL_TAB_HEIGHT)
    };

    mouse_area(tab_box)
        .on_press(TabMessage::Pressed(tab.id))
        .on_release(TabMessage::Released)
        .on_double_click(TabMessage::StartRename(tab.id))
        .on_middle_press(TabMessage::RequestClose(tab.id))
        .on_right_press(TabMessage::OpenMenu(tab.id))
        .on_enter(TabMessage::Entered(tab.id))
        .on_exit(TabMessage::Exited(tab.id))
        .into()
}

/// A tab's `body` with the active tab's accent along the edge facing the terminal, so the tab
/// looks attached to it.
fn with_accent<'a>(
    body: Element<'a, TabMessage>,
    active: bool,
    state: BarState<'_>,
) -> Element<'a, TabMessage> {
    let colors = state.colors;
    let indicator = container(Space::new()).style(move |_| {
        container::Style::default().background(if active {
            colors.accent
        } else {
            Color::TRANSPARENT
        })
    });
    if state.position.is_horizontal() {
        let accent_on_top = state.position == BarPosition::Bottom;
        let (top, bottom) = if accent_on_top {
            (2.0, 4.0)
        } else {
            (4.0, 2.0)
        };
        let body = container(body)
            .padding(Padding {
                top,
                right: LABEL_PADDING_RIGHT,
                bottom,
                left: LABEL_PADDING_LEFT,
            })
            .height(Fill)
            .center_y(Fill);
        let indicator = indicator.width(Fill).height(ACCENT_THICKNESS);
        if accent_on_top {
            column![indicator, body].into()
        } else {
            column![body, indicator].into()
        }
    } else {
        let body = container(body)
            .padding(Padding {
                top: 6.0,
                right: VERTICAL_LABEL_PADDING_RIGHT,
                bottom: 6.0,
                left: VERTICAL_LABEL_PADDING_LEFT,
            })
            .width(Fill);
        let indicator = indicator.width(ACCENT_THICKNESS).height(Fill);
        let tab = if state.position == BarPosition::Left {
            row![body, indicator]
        } else {
            row![indicator, body]
        };
        tab.height(Length::Shrink).into()
    }
}

/// A dot in front of the label of a tab that rang the bell (accent) or printed output (muted).
fn attention_dot<'a>(attention: Attention, colors: UiColors) -> Option<Element<'a, TabMessage>> {
    let color = match attention {
        Attention::None => return None,
        Attention::Activity => colors.muted,
        Attention::Bell => colors.accent,
    };
    Some(
        text(ATTENTION_DOT)
            .size(ATTENTION_DOT_SIZE)
            .color(color)
            .wrapping(Wrapping::None)
            .into(),
    )
}

fn icon_button(label: &str, color: Color, colors: UiColors) -> button::Button<'_, TabMessage> {
    button(text(label).size(LABEL_SIZE + 3.0).center())
        .padding([0.0, CLOSE_PADDING])
        .style(move |_, status| colors.ghost_button(color, status))
}

#[cfg(test)]
mod tests {
    use super::{SPACING, ScrollDelta, StripLayout, wheel_pixels};

    /// Five 100px tabs in a strip that shows 250px.
    fn crowded_strip() -> StripLayout {
        StripLayout {
            sizes: vec![100.0; 5],
            viewport: 250.0,
        }
    }

    #[test]
    fn the_strip_leaves_room_for_the_new_tab_button() {
        let layout = StripLayout::new(vec![], 400.0, 32.0);
        assert!((layout.viewport - (400.0 - 3.0 * SPACING - 32.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn tabs_that_fit_take_only_their_own_room_and_never_scroll() {
        let layout = StripLayout {
            sizes: vec![100.0, 50.0],
            viewport: 500.0,
        };
        assert!((layout.visible() - (150.0 + SPACING)).abs() < f32::EPSILON);
        assert!(layout.clamped(80.0).abs() < f32::EPSILON);
        assert!(layout.revealing(80.0, 1).abs() < f32::EPSILON);
    }

    #[test]
    fn an_empty_strip_has_no_size() {
        let layout = StripLayout::new(vec![], 400.0, 32.0);
        assert!(layout.visible().abs() < f32::EPSILON);
    }

    #[test]
    fn revealing_scrolls_only_as_far_as_needed() {
        let layout = crowded_strip();
        let last_end = 5.0 * 100.0 + 4.0 * SPACING;
        assert!((layout.revealing(0.0, 4) - (last_end - 250.0)).abs() < f32::EPSILON);
        assert!(layout.revealing(200.0, 0).abs() < f32::EPSILON);
        let second_start = 100.0 + SPACING;
        assert!((layout.revealing(150.0, 1) - second_start).abs() < f32::EPSILON);
    }

    #[test]
    fn a_visible_tab_does_not_move_the_strip() {
        assert!((crowded_strip().revealing(110.0, 2) - 110.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_tab_larger_than_the_strip_shows_its_start() {
        let layout = StripLayout {
            sizes: vec![100.0, 300.0, 100.0],
            viewport: 250.0,
        };
        let start = 100.0 + SPACING;
        assert!((layout.revealing(0.0, 1) - start).abs() < f32::EPSILON);
    }

    #[test]
    fn offsets_stay_inside_the_strip() {
        let layout = crowded_strip();
        let end = layout.content() - layout.viewport;
        assert!(layout.clamped(-20.0).abs() < f32::EPSILON);
        assert!((layout.clamped(9_000.0) - end).abs() < f32::EPSILON);
        assert!((layout.revealing(9_000.0, 99) - end).abs() < f32::EPSILON);
    }

    #[test]
    fn a_wheel_scrolls_whichever_way_it_turns() {
        let down = ScrollDelta::Lines { x: 0.0, y: -1.0 };
        assert!((wheel_pixels(down) - super::WHEEL_LINE).abs() < f32::EPSILON);
        let sideways = ScrollDelta::Pixels { x: 12.0, y: 3.0 };
        assert!((wheel_pixels(sideways) + 12.0).abs() < f32::EPSILON);
    }

    #[test]
    fn tabs_share_the_bar_within_limits() {
        assert!((super::tab_width(1600.0, 2) - super::MAX_TAB_WIDTH).abs() < f32::EPSILON);
        let crowded = super::tab_width(1000.0, 6);
        assert!(crowded > super::MIN_TAB_WIDTH && crowded < super::MAX_TAB_WIDTH);
        assert!((super::tab_width(300.0, 40) - super::MIN_TAB_WIDTH).abs() < f32::EPSILON);
        assert!(super::tab_width(1600.0, 0) <= super::MAX_TAB_WIDTH);
    }

    #[test]
    fn fitted_tabs_follow_their_labels_within_limits() {
        let widths = super::fitted_widths(1600.0, &[150.0, 30.0, 900.0]);
        assert_eq!(
            widths,
            vec![150.0, super::MIN_TAB_WIDTH, super::MAX_TAB_WIDTH]
        );
    }

    #[test]
    fn crowded_fitted_tabs_keep_short_ones_and_share_the_rest() {
        let natural = [140.0, 300.0, 300.0];
        let widths = super::fitted_widths(600.0, &natural);
        let available = super::available_width(600.0, natural.len());
        assert!((widths[0] - 140.0).abs() < f32::EPSILON);
        assert!((widths[1] - widths[2]).abs() < f32::EPSILON);
        assert!((widths.iter().sum::<f32>() - available).abs() < 0.01);
    }

    #[test]
    fn labels_that_fit_are_kept() {
        let label = "short";
        let shown = super::ellipsize(label, super::label_width(label));
        assert_eq!(shown, label);
    }

    #[test]
    fn long_labels_are_shortened_with_an_ellipsis() {
        let label = "a very long tab name that will not fit — ünïcode";
        let room = super::label_width("a very long");
        let shown = super::ellipsize(label, room);
        assert!(shown.ends_with(super::ELLIPSIS));
        assert!(label.starts_with(shown.trim_end_matches(super::ELLIPSIS)));
        assert!(super::label_width(&shown) <= room);
    }

    #[test]
    fn labels_shrink_to_a_bare_ellipsis_when_nothing_fits() {
        assert_eq!(super::ellipsize("abcdef", 0.0), super::ELLIPSIS);
    }

    #[test]
    fn longer_labels_need_wider_tabs() {
        let none = super::Attention::None;
        assert!(
            super::natural_width("a much longer tab name", none) > super::natural_width("sh", none)
        );
    }

    #[test]
    fn a_marked_tab_leaves_room_for_its_dot() {
        use super::{Attention, BarPosition, label_room, natural_width};
        assert!(natural_width("sh", Attention::Bell) > natural_width("sh", Attention::None));
        assert!(
            label_room(BarPosition::Top, 200.0, Attention::Activity)
                < label_room(BarPosition::Top, 200.0, Attention::None)
        );
    }
}
