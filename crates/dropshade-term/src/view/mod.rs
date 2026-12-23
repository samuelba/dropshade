//! The iced canvas program that draws a terminal and turns user input into interactions.

mod draw;
mod pointer;
mod scrollbar;
mod wheel;
mod widget;

use std::time::Instant;

use alacritty_terminal::term::TermMode;
use iced::advanced::input_method;
use iced::widget::canvas::{self, Action, Event, Geometry};
use iced::{Font, Point, Rectangle, Renderer, Theme, keyboard, mouse, window};

use crate::colors::Palette;
use crate::hints::HintInput;
use crate::input::{self, InputConfig, KeyPress, Resolution, Shortcut};
use crate::mouse::{CellPosition, reporting_active};
use crate::size::{CellSize, GridSize, Side};
use crate::terminal::{LinkSpan, SelectionKind, Terminal};
use crate::vi::{self, ViAction};

pub use pointer::PointerState;
pub use scrollbar::ScrollPosition;
pub use wheel::WheelScale;
pub use widget::TerminalWidget;

use scrollbar::{Outcome, ScrollbarState};
use wheel::Step;

/// Visual settings shared by every terminal view.
#[derive(Debug, Clone)]
pub struct ViewStyle {
    pub palette: Palette,
    pub font: Font,
    pub font_size: f32,
    pub cell: CellSize,
    pub padding: f32,
    pub background_opacity: f32,
    pub scrollbar: bool,
}

/// Something the user did that the application should apply to the terminal.
#[derive(Debug, Clone, PartialEq)]
pub enum Interaction {
    Input(Vec<u8>),
    Resize(GridSize),
    Scroll(i32),
    /// Scroll so the viewport is this many lines above the live end (from the scrollbar).
    ScrollTo(usize),
    Shortcut(Shortcut),
    Select {
        kind: SelectionKind,
        at: CellPosition,
        side: Side,
    },
    ExtendSelection {
        at: CellPosition,
        side: Side,
    },
    /// The mouse button was released after selecting; the selection becomes the primary one.
    FinishSelection,
    PastePrimary,
    /// Ctrl+click: open the link under this cell, if there is one.
    OpenLink(CellPosition),
    /// Right-click outside mouse reporting: open the context menu at this window position, for
    /// the clicked cell.
    ContextMenu {
        position: Point,
        cell: CellPosition,
    },
    /// A key pressed in vi mode.
    Vi(ViAction),
    /// A key pressed while quick select labels are shown.
    Hint(HintInput),
}

/// Per-widget state kept by iced between events.
#[derive(Debug)]
pub struct ViewState {
    pointer: PointerState,
    scrollbar: ScrollbarState,
    focused: bool,
    /// Text the input method is composing, shown at the cursor until it is committed.
    preedit: Option<String>,
    /// The first key of a two-key vi command (`gg`).
    vi_pending: Option<char>,
    /// The link last drawn underlined under the pointer, to redraw when it changes.
    hovered_link: Option<LinkSpan>,
}

impl Default for ViewState {
    fn default() -> Self {
        Self {
            pointer: PointerState::default(),
            scrollbar: ScrollbarState::default(),
            focused: true,
            preedit: None,
            vi_pending: None,
            hovered_link: None,
        }
    }
}

#[expect(
    clippy::struct_excessive_bools,
    reason = "independent options of one view, each set by its own builder method"
)]
pub struct TerminalView<'a, Message> {
    terminal: &'a Terminal,
    style: &'a ViewStyle,
    input: &'a InputConfig,
    on_interaction: Box<dyn Fn(Interaction) -> Message + 'a>,
    cursor_visible: bool,
    bell: bool,
    accepts_input: bool,
    active: bool,
    split: bool,
    dim: f32,
    zoomed: bool,
    wheel_scale: WheelScale,
}

impl<Message> std::fmt::Debug for TerminalView<'_, Message> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("TerminalView")
            .field("terminal", self.terminal)
            .finish_non_exhaustive()
    }
}

impl<'a, Message> TerminalView<'a, Message> {
    pub fn new(
        terminal: &'a Terminal,
        style: &'a ViewStyle,
        input: &'a InputConfig,
        on_interaction: impl Fn(Interaction) -> Message + 'a,
    ) -> Self {
        Self {
            terminal,
            style,
            input,
            on_interaction: Box::new(on_interaction),
            cursor_visible: true,
            bell: false,
            accepts_input: true,
            active: true,
            split: false,
            dim: 0.0,
            zoomed: false,
            wheel_scale: WheelScale::default(),
        }
    }

    /// Marks a pane that fills its tab while the others are hidden.
    #[must_use]
    pub fn zoomed(self, zoomed: bool) -> Self {
        Self { zoomed, ..self }
    }

    /// Undoes the display scale in wheel and touchpad movements.
    #[must_use]
    pub fn wheel_scale(self, wheel_scale: WheelScale) -> Self {
        Self {
            wheel_scale,
            ..self
        }
    }

    /// Whether the tab has other panes. Without them, the pane shortcuts (moving the focus,
    /// resizing, zooming) give their keys to the program instead.
    #[must_use]
    pub fn split(self, split: bool) -> Self {
        Self { split, ..self }
    }

    /// Fades the terminal towards its background by this much (0 to 1), for unfocused panes.
    #[must_use]
    pub fn dim(self, dim: f32) -> Self {
        Self { dim, ..self }
    }

    /// Whether this terminal has the keyboard among the panes of its tab. The others ignore
    /// key presses and the input method, and show a hollow cursor; the mouse works in all.
    #[must_use]
    pub fn active(self, active: bool) -> Self {
        Self { active, ..self }
    }

    /// Whether key presses and IME input reach this terminal.
    fn takes_keys(&self) -> bool {
        self.accepts_input && self.active
    }

    /// Stops keyboard and IME input from reaching the terminal, e.g. while a dialog is open.
    #[must_use]
    pub fn accepts_input(self, accepts_input: bool) -> Self {
        Self {
            accepts_input,
            ..self
        }
    }

    /// Hides the cursor for the "off" phase of blinking.
    #[must_use]
    pub fn cursor_visible(self, cursor_visible: bool) -> Self {
        Self {
            cursor_visible,
            ..self
        }
    }

    /// Flashes the terminal for the visual bell.
    #[must_use]
    pub fn bell(self, bell: bool) -> Self {
        Self { bell, ..self }
    }

    /// Where the input method should anchor its candidate window, in window coordinates.
    fn ime_cursor(&self, bounds: Rectangle) -> Option<Rectangle> {
        let cursor = self.terminal.cursor_position()?;
        let cell = self.style.cell;
        #[allow(clippy::cast_precision_loss)]
        Some(Rectangle {
            x: bounds.x + self.style.padding + cursor.column as f32 * cell.width,
            y: bounds.y + self.style.padding + cursor.line as f32 * cell.height,
            width: cell.width,
            height: cell.height,
        })
    }

    fn input_method_event(
        &self,
        state: &mut ViewState,
        event: &input_method::Event,
    ) -> Action<Message> {
        if self.terminal.vi_mode() || self.terminal.hints_active() {
            state.preedit = None;
            return Action::capture();
        }
        match event {
            input_method::Event::Preedit(text, _) => {
                state.preedit = (!text.is_empty()).then(|| text.clone());
                Action::request_redraw().and_capture()
            }
            input_method::Event::Commit(text) => {
                state.preedit = None;
                let input = Interaction::Input(text.as_bytes().to_vec());
                Action::publish((self.on_interaction)(input)).and_capture()
            }
            input_method::Event::Opened | input_method::Event::Closed => {
                state.preedit = None;
                Action::request_redraw()
            }
        }
    }

    fn grid_size_for(&self, bounds: Rectangle) -> GridSize {
        let inner = 2.0 * self.style.padding;
        GridSize::fitting(bounds.width - inner, bounds.height - inner, self.style.cell)
    }

    fn pointer_context(&self, bounds: Rectangle, cursor: mouse::Cursor) -> pointer::PointerContext {
        pointer::PointerContext {
            mode: self.terminal.mode(),
            grid: self.terminal.size(),
            cell: self.style.cell,
            padding: self.style.padding,
            position: cursor
                .position()
                .map(|p| Point::new(p.x - bounds.x, p.y - bounds.y)),
            origin: bounds.position(),
            over: cursor.is_over(bounds),
            now: Instant::now(),
            middle_click_pastes: false,
        }
    }

    /// Whether the foreground program is one whose mouse mode leaves middle-click to us.
    fn middle_click_pastes(&self) -> bool {
        let programs = &self.input.middle_click_paste_programs;
        !programs.is_empty()
            && self
                .terminal
                .foreground_process()
                .is_some_and(|process| programs.contains(&process.name))
    }

    /// The link under the pointer while Ctrl is held, which Ctrl+click would open.
    fn hovered_link(
        &self,
        modifiers: keyboard::Modifiers,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<LinkSpan> {
        if !modifiers.control() {
            return None;
        }
        let position = cursor.position_in(bounds)?;
        if self
            .scrollbar(bounds)
            .is_some_and(|geometry| geometry.contains(position))
        {
            return None;
        }
        let (cell, _) = self.terminal.size().cell_at(
            position.x,
            position.y,
            self.style.cell,
            self.style.padding,
        );
        self.terminal.link_span_at(cell)
    }

    fn scrollbar(&self, bounds: Rectangle) -> Option<scrollbar::Geometry> {
        if !self.style.scrollbar {
            return None;
        }
        scrollbar::geometry(bounds.size(), self.terminal.scroll_position())
    }

    fn mouse_event(
        &self,
        state: &mut ViewState,
        event: &mouse::Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let mut ctx = self.pointer_context(bounds, cursor);
        if matches!(event, mouse::Event::ButtonPressed(mouse::Button::Middle)) {
            ctx.middle_click_pastes = self.middle_click_pastes();
        }
        let current = self.terminal.scroll_position().offset;
        let geometry = self.scrollbar(bounds);
        match scrollbar::handle(&mut state.scrollbar, event, geometry, ctx.position, current) {
            Outcome::Captured(Some(interaction)) => {
                Some(Action::publish((self.on_interaction)(interaction)).and_capture())
            }
            Outcome::Captured(None) => Some(Action::request_redraw().and_capture()),
            Outcome::Ignored => {
                let interaction = pointer::handle(&mut state.pointer, event, ctx)?;
                Some(Action::publish((self.on_interaction)(interaction)).and_capture())
            }
        }
    }

    fn key_pressed(&self, state: &mut ViewState, press: KeyPress<'_>) -> Option<Interaction> {
        let resolution = match input::resolve(press.key, press.modifiers, &self.input.bindings) {
            Resolution::Shortcut(shortcut) if shortcut.needs_split() && !self.split => {
                Resolution::Encode
            }
            resolution => resolution,
        };
        if let Resolution::Shortcut(shortcut) = resolution {
            state.vi_pending = None;
            return Some(Interaction::Shortcut(shortcut));
        }
        if self.terminal.hints_active() {
            return hint_input(press).map(Interaction::Hint);
        }
        if self.terminal.vi_mode() {
            return vi::resolve(press, &mut state.vi_pending).map(Interaction::Vi);
        }
        state.vi_pending = None;
        match resolution {
            Resolution::Shortcut(shortcut) => Some(Interaction::Shortcut(shortcut)),
            Resolution::Send(bytes) => Some(Interaction::Input(bytes)),
            Resolution::Encode => {
                input::encode(press, self.terminal.mode(), self.input).map(Interaction::Input)
            }
        }
    }

    fn wheel(
        &self,
        state: &mut PointerState,
        delta: mouse::ScrollDelta,
        ctx: pointer::PointerContext,
    ) -> Option<Interaction> {
        let reporting = reporting_active(ctx.mode, state.modifiers);
        let step = if reporting {
            Step::Notch
        } else {
            Step::Line {
                per_notch: self.input.wheel_lines.into(),
                height: self.style.cell.height,
            }
        };
        let steps = state.wheel.advance(step, self.wheel_scale.undo(delta));
        if steps == 0 {
            return None;
        }
        if reporting {
            return pointer::wheel_report(state, steps, ctx);
        }
        let mode = self.terminal.mode();
        if mode.contains(TermMode::ALT_SCREEN | TermMode::ALTERNATE_SCROLL) {
            return Some(Interaction::Input(alternate_scroll(steps, mode)));
        }
        Some(Interaction::Scroll(steps))
    }
}

impl<Message> TerminalView<'_, Message> {
    fn handle_event(
        &self,
        state: &mut ViewState,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        match event {
            Event::Keyboard(keyboard::Event::KeyPressed { .. }) | Event::InputMethod(_)
                if !self.takes_keys() =>
            {
                None
            }
            Event::Window(window::Event::RedrawRequested(_) | window::Event::Resized(_)) => {
                let size = self.grid_size_for(bounds);
                (size != self.terminal.size())
                    .then(|| Action::publish((self.on_interaction)(Interaction::Resize(size))))
            }
            Event::Keyboard(keyboard::Event::KeyPressed {
                key,
                modified_key,
                location,
                modifiers,
                text,
                ..
            }) => {
                // `key` ignores Num Lock, which would turn every keypad digit into navigation.
                let key = if *location == keyboard::Location::Numpad {
                    modified_key
                } else {
                    key
                };
                let press = KeyPress {
                    key,
                    modifiers: *modifiers,
                    text: text.as_deref(),
                };
                match self.key_pressed(state, press) {
                    Some(interaction) => {
                        Some(Action::publish((self.on_interaction)(interaction)).and_capture())
                    }
                    // In vi mode and quick select every key stays here, even ones that do nothing.
                    None if self.terminal.vi_mode() || self.terminal.hints_active() => {
                        Some(Action::capture())
                    }
                    None => None,
                }
            }
            Event::Keyboard(keyboard::Event::ModifiersChanged(modifiers)) => {
                state.pointer.modifiers = *modifiers;
                None
            }
            Event::Window(window::Event::Focused | window::Event::Unfocused) => {
                state.focused = matches!(event, Event::Window(window::Event::Focused));
                Some(Action::request_redraw())
            }
            Event::InputMethod(ime_event) => Some(self.input_method_event(state, ime_event)),
            Event::Mouse(mouse::Event::WheelScrolled { delta }) if cursor.is_over(bounds) => {
                let ctx = self.pointer_context(bounds, cursor);
                let interaction = self.wheel(&mut state.pointer, *delta, ctx)?;
                Some(Action::publish((self.on_interaction)(interaction)).and_capture())
            }
            Event::Mouse(mouse_event) => self.mouse_event(state, mouse_event, bounds, cursor),
            _ => None,
        }
    }
}

/// Input only reaches a surface that has the keyboard focus. layershellev 0.19 sends no `Focused`
/// when the keyboard re-enters the surface it last left, so input stands in for it there.
fn implies_focus(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::KeyPressed { .. })
            | Event::Mouse(mouse::Event::ButtonPressed(_))
    )
}

/// Events that can change which link is underlined under the pointer.
fn moves_hover(event: &Event) -> bool {
    matches!(
        event,
        Event::Keyboard(keyboard::Event::ModifiersChanged(_))
            | Event::Mouse(mouse::Event::CursorMoved { .. } | mouse::Event::CursorLeft)
    )
}

impl<Message> canvas::Program<Message> for TerminalView<'_, Message> {
    type State = ViewState;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<Action<Message>> {
        let refocused = !state.focused && implies_focus(event);
        if refocused {
            state.focused = true;
        }
        let action = self.handle_event(state, event, bounds, cursor);
        let hover_changed = moves_hover(event) && {
            let hovered = self.hovered_link(state.pointer.modifiers, bounds, cursor);
            let changed = hovered != state.hovered_link;
            state.hovered_link = hovered;
            changed
        };
        if refocused || hover_changed {
            action.or_else(|| Some(Action::request_redraw()))
        } else {
            action
        }
    }

    fn mouse_interaction(
        &self,
        state: &Self::State,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> mouse::Interaction {
        if state.scrollbar.dragging() {
            return mouse::Interaction::default();
        }
        let Some(position) = cursor.position_in(bounds) else {
            return mouse::Interaction::default();
        };
        if self
            .scrollbar(bounds)
            .is_some_and(|geometry| geometry.contains(position))
        {
            return mouse::Interaction::default();
        }
        if self
            .hovered_link(state.pointer.modifiers, bounds, cursor)
            .is_some()
        {
            return mouse::Interaction::Pointer;
        }
        mouse::Interaction::Text
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        cursor: mouse::Cursor,
    ) -> Vec<Geometry> {
        vec![self.render(state, renderer, bounds, cursor)]
    }
}

/// Esc ends quick select; letters type label keys, with Shift to open the pick.
fn hint_input(press: KeyPress<'_>) -> Option<HintInput> {
    if matches!(
        press.key,
        keyboard::Key::Named(keyboard::key::Named::Escape)
    ) {
        return Some(HintInput::Cancel);
    }
    if press.modifiers.control() || press.modifiers.alt() || press.modifiers.logo() {
        return None;
    }
    vi::typed_char(press)
        .filter(char::is_ascii_alphabetic)
        .map(HintInput::Key)
}

fn alternate_scroll(lines: i32, mode: TermMode) -> Vec<u8> {
    let arrow: &[u8] = match (lines > 0, mode.contains(TermMode::APP_CURSOR)) {
        (true, true) => b"\x1bOA",
        (true, false) => b"\x1b[A",
        (false, true) => b"\x1bOB",
        (false, false) => b"\x1b[B",
    };
    arrow.repeat(lines.unsigned_abs() as usize)
}

#[cfg(test)]
mod tests;
