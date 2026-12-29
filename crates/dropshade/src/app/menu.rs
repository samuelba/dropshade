//! The terminal's right-click menu, with submenus for the panes and for zoom.

use iced::widget::scrollable::Scrollable;
use iced::widget::{
    Button, Column, Space, button, container, mouse_area, pin, row, scrollable, stack, text,
};
use iced::{Element, Fill, Padding, Point, Size, Task};

use dropshade_term::Shortcut;
use dropshade_term::input::shortcut_label;
use dropshade_term::mouse::CellPosition;

use super::view::slim_scrollbar;
use super::zoom::Zoom;
use super::{App, Message};
use crate::theme::UiColors;

const MENU_WIDTH: f32 = 250.0;
const SUBMENU_WIDTH: f32 = 210.0;
const MENU_ITEM_HEIGHT: f32 = 30.0;
const SEPARATOR_HEIGHT: f32 = 9.0;
const CARD_PADDING: f32 = 4.0;
/// What the menus keep free between themselves and the window's edges.
const EDGE_GAP: f32 = 6.0;
const TEXT_SIZE: f32 = 13.0;

#[derive(Debug, Clone, Copy)]
pub enum MenuAction {
    Copy,
    Paste,
    SelectCommandOutput,
    SelectWithKeyboard,
    NewTab,
    Find,
    ShowSubmenu(Submenu),
    HideSubmenu,
    /// The menu is scrolled down this far.
    Scrolled(f32),
    SplitRight,
    SplitDown,
    TogglePaneZoom,
    ClosePane,
    ZoomIn,
    ZoomOut,
    ZoomNormal,
    ToggleMaximize,
    Reset,
    ResetAndClear,
    Settings,
    About,
    Dismiss,
}

/// A menu entry that opens more entries beside it.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Submenu {
    Panes,
    Zoom,
}

impl Submenu {
    const fn label(self) -> &'static str {
        match self {
            Self::Panes => "Panes",
            Self::Zoom => "Zoom",
        }
    }
}

/// The open context menu: where it is, the cell it was opened on (none when opened from the tab
/// bar), which submenu is showing, and how far it is scrolled down.
#[derive(Debug, Clone, Copy)]
pub(super) struct TerminalMenu {
    pub position: Point,
    pub cell: Option<CellPosition>,
    pub submenu: Option<Submenu>,
    pub scroll: f32,
}

impl TerminalMenu {
    pub fn at(position: Point, cell: Option<CellPosition>) -> Self {
        Self {
            position,
            cell,
            submenu: None,
            scroll: 0.0,
        }
    }
}

impl App {
    pub(super) fn menu_action(&mut self, action: MenuAction) -> Task<Message> {
        if let Some(menu) = self.terminal_menu.as_mut() {
            match action {
                MenuAction::ShowSubmenu(submenu) => {
                    menu.submenu = Some(submenu);
                    return Task::none();
                }
                MenuAction::HideSubmenu => {
                    menu.submenu = None;
                    return Task::none();
                }
                MenuAction::Scrolled(offset) => {
                    menu.scroll = offset;
                    return Task::none();
                }
                _ => {}
            }
        }
        let menu = self.terminal_menu.take();
        let shortcut = match action {
            MenuAction::SelectCommandOutput => {
                return self.select_command_output(menu.and_then(|menu| menu.cell));
            }
            MenuAction::SelectWithKeyboard => dropshade_term::Shortcut::ToggleViMode,
            MenuAction::Copy => dropshade_term::Shortcut::Copy,
            MenuAction::Paste => dropshade_term::Shortcut::Paste,
            MenuAction::NewTab => dropshade_term::Shortcut::NewTab,
            MenuAction::Find => dropshade_term::Shortcut::Search,
            MenuAction::SplitRight => dropshade_term::Shortcut::SplitRight,
            MenuAction::SplitDown => dropshade_term::Shortcut::SplitDown,
            MenuAction::TogglePaneZoom => dropshade_term::Shortcut::TogglePaneZoom,
            MenuAction::ClosePane => dropshade_term::Shortcut::ClosePane,
            MenuAction::ToggleMaximize => dropshade_term::Shortcut::ToggleMaximize,
            MenuAction::ZoomIn => return self.set_zoom(self.zoom.zoom_in()),
            MenuAction::ZoomOut => return self.set_zoom(self.zoom.zoom_out()),
            MenuAction::ZoomNormal => return self.set_zoom(Zoom::default()),
            MenuAction::Reset => return self.reset_terminal(false),
            MenuAction::ResetAndClear => return self.reset_terminal(true),
            MenuAction::Settings => return self.open_settings(),
            MenuAction::About => return self.open_about(),
            MenuAction::ShowSubmenu(_)
            | MenuAction::HideSubmenu
            | MenuAction::Scrolled(_)
            | MenuAction::Dismiss => return Task::none(),
        };
        self.shortcut(shortcut)
    }

    pub(super) fn set_zoom(&mut self, zoom: Zoom) -> Task<Message> {
        if zoom != self.zoom {
            self.zoom = zoom;
            self.apply_settings();
        }
        Task::none()
    }

    fn reset_terminal(&mut self, clear: bool) -> Task<Message> {
        if let Some(session) = self.focused_session_mut() {
            if clear {
                session.terminal.reset_and_clear();
            } else {
                session.terminal.reset();
            }
        }
        Task::none()
    }

    pub(super) fn terminal_menu_layer(&self, menu: TerminalMenu) -> Element<'_, Message> {
        let colors = self.settings.colors;
        let terminal = self.focused_session().map(|session| &session.terminal);
        let has_selection = terminal.is_some_and(|terminal| terminal.selection_text().is_some());
        let has_output = terminal.is_some_and(|terminal| terminal.has_command_output(menu.cell));
        let bindings = &self.settings.input.bindings;
        let item = |label: &'static str, action: MenuAction| {
            mouse_area(item_button(colors, label, Some(action), None))
                .on_enter(Message::Menu(MenuAction::HideSubmenu))
        };
        let shortcut_item = |label: &'static str, action: MenuAction, shortcut: Shortcut| {
            let enabled = match action {
                MenuAction::Copy => has_selection,
                MenuAction::SelectCommandOutput => has_output,
                _ => true,
            };
            let hint = shortcut_label(shortcut, bindings);
            mouse_area(item_button(colors, label, enabled.then_some(action), hint))
                .on_enter(Message::Menu(MenuAction::HideSubmenu))
        };
        let mut entries = Entries::new(menu.submenu)
            .item(shortcut_item("Copy", MenuAction::Copy, Shortcut::Copy))
            .item(shortcut_item("Paste", MenuAction::Paste, Shortcut::Paste))
            .item(shortcut_item(
                "Select Command Output",
                MenuAction::SelectCommandOutput,
                Shortcut::SelectCommandOutput,
            ))
            .item(shortcut_item(
                "Select with Keyboard",
                MenuAction::SelectWithKeyboard,
                Shortcut::ToggleViMode,
            ))
            .separator(colors)
            .item(shortcut_item(
                "New Tab",
                MenuAction::NewTab,
                Shortcut::NewTab,
            ))
            .item(shortcut_item("Find…", MenuAction::Find, Shortcut::Search))
            .submenu(colors, Submenu::Panes)
            .separator(colors)
            .submenu(colors, Submenu::Zoom)
            .separator(colors)
            .item(shortcut_item(
                "Toggle Maximize",
                MenuAction::ToggleMaximize,
                Shortcut::ToggleMaximize,
            ))
            .separator(colors)
            .item(item("Reset", MenuAction::Reset))
            .item(item("Reset and Clean", MenuAction::ResetAndClear))
            .separator(colors)
            .item(shortcut_item(
                "Settings…",
                MenuAction::Settings,
                Shortcut::OpenSettings,
            ))
            .item(item("About Dropshade", MenuAction::About));
        if self.release.is_some() {
            entries = entries.item(item("Update Available…", MenuAction::About));
        }
        let Entries { height, open, .. } = entries;
        let anchor = menu_position(menu.position, self.window_size, height);
        let items = entries.scroll_area().on_scroll(|viewport| {
            Message::Menu(MenuAction::Scrolled(viewport.absolute_offset().y))
        });
        let card = self.menu_card(items, MENU_WIDTH);
        let dismiss = mouse_area(Space::new().width(Fill).height(Fill))
            .on_press(Message::Menu(MenuAction::Dismiss))
            .on_right_press(Message::Menu(MenuAction::Dismiss));
        let mut layers = vec![dismiss.into(), pin(card).position(anchor).into()];
        if let Some((submenu, top)) = open {
            let scroll = menu.scroll.min(max_scroll(height, self.window_size));
            let entries = match submenu {
                Submenu::Panes => self.panes_submenu(),
                Submenu::Zoom => self.zoom_submenu(),
            };
            let position = submenu_position(anchor, self.window_size, top - scroll, entries.height);
            let card = self.menu_card(entries.scroll_area(), SUBMENU_WIDTH);
            layers.push(pin(card).position(position).into());
        }
        stack(layers).into()
    }

    /// The surface around a menu's entries, no taller than the window.
    fn menu_card<'a>(&self, items: Scrollable<'a, Message>, width: f32) -> Element<'a, Message> {
        let colors = self.settings.colors;
        let card = container(items)
            .padding(Padding::new(CARD_PADDING).right(0.0))
            .width(width)
            .max_height(available_height(self.window_size))
            .style(move |_| colors.surface_style());
        self.modal(card)
    }

    fn panes_submenu(&self) -> Entries<'static> {
        let colors = self.settings.colors;
        let bindings = &self.settings.input.bindings;
        let panes = self.tabs.active().map(|tab| &tab.content);
        let split = panes.is_some_and(crate::tabs::Panes::is_split);
        let zoom_label = if panes.is_some_and(crate::tabs::Panes::zoomed) {
            "Show All Panes"
        } else {
            "Zoom Pane"
        };
        Entries::new(None)
            .item(item_button(
                colors,
                "Split Right",
                Some(MenuAction::SplitRight),
                shortcut_label(Shortcut::SplitRight, bindings),
            ))
            .item(item_button(
                colors,
                "Split Down",
                Some(MenuAction::SplitDown),
                shortcut_label(Shortcut::SplitDown, bindings),
            ))
            .item(item_button(
                colors,
                zoom_label,
                split.then_some(MenuAction::TogglePaneZoom),
                shortcut_label(Shortcut::TogglePaneZoom, bindings),
            ))
            .item(item_button(
                colors,
                "Close Pane",
                Some(MenuAction::ClosePane),
                shortcut_label(Shortcut::ClosePane, bindings),
            ))
    }

    fn zoom_submenu(&self) -> Entries<'static> {
        let colors = self.settings.colors;
        let zoom = self.zoom;
        let bindings = &self.settings.input.bindings;
        Entries::new(None)
            .item(item_button(
                colors,
                "Zoom In",
                zoom.can_zoom_in().then_some(MenuAction::ZoomIn),
                shortcut_label(Shortcut::ZoomIn, bindings),
            ))
            .item(item_button(
                colors,
                "Zoom Out",
                zoom.can_zoom_out().then_some(MenuAction::ZoomOut),
                shortcut_label(Shortcut::ZoomOut, bindings),
            ))
            .item(item_button(
                colors,
                "Normal Size",
                (!zoom.is_normal()).then_some(MenuAction::ZoomNormal),
                shortcut_label(Shortcut::ZoomReset, bindings),
            ))
    }
}

/// A menu's entries and what placing the menu takes: how tall its card is, and the open submenu
/// with the top of the entry that opens it.
struct Entries<'a> {
    column: Column<'a, Message>,
    height: f32,
    shown: Option<Submenu>,
    open: Option<(Submenu, f32)>,
}

impl<'a> Entries<'a> {
    fn new(shown: Option<Submenu>) -> Self {
        Self {
            column: Column::new(),
            height: 2.0 * CARD_PADDING,
            shown,
            open: None,
        }
    }

    fn push(self, entry: impl Into<Element<'a, Message>>, height: f32) -> Self {
        Self {
            column: self.column.push(entry),
            height: self.height + height,
            ..self
        }
    }

    fn item(self, item: impl Into<Element<'a, Message>>) -> Self {
        self.push(item, MENU_ITEM_HEIGHT)
    }

    fn separator(self, colors: UiColors) -> Self {
        self.push(separator(colors), SEPARATOR_HEIGHT)
    }

    fn submenu(self, colors: UiColors, submenu: Submenu) -> Self {
        let shown = self.shown == Some(submenu);
        let top = self.height - CARD_PADDING;
        let open = shown.then_some((submenu, top)).or(self.open);
        Self { open, ..self }.item(submenu_item(colors, submenu, shown))
    }

    /// Scrolls when it does not fit. The scrollbar floats over the card's right padding.
    fn scroll_area(self) -> Scrollable<'a, Message> {
        scrollable(self.column.padding(Padding::ZERO.right(CARD_PADDING)))
            .direction(slim_scrollbar(1.0))
    }
}

fn item_button(
    colors: UiColors,
    label: &'static str,
    action: Option<MenuAction>,
    shortcut: Option<String>,
) -> Button<'static, Message> {
    let color = if action.is_some() {
        colors.text
    } else {
        colors.muted
    };
    let content = row![
        text(label).size(TEXT_SIZE),
        Space::new().width(Fill),
        text(shortcut.unwrap_or_default())
            .size(TEXT_SIZE)
            .color(colors.muted),
    ];
    button(content)
        .width(Fill)
        .height(MENU_ITEM_HEIGHT)
        .padding([7, 10])
        .style(move |_, status| colors.ghost_button(color, status))
        .on_press_maybe(action.map(Message::Menu))
}

/// The entry that opens a submenu, highlighted while the submenu is open.
fn submenu_item(colors: UiColors, submenu: Submenu, open: bool) -> Element<'static, Message> {
    let label = row![
        text(submenu.label()).size(TEXT_SIZE),
        Space::new().width(Fill),
        text("›").size(TEXT_SIZE),
    ];
    let button = button(label)
        .width(Fill)
        .height(MENU_ITEM_HEIGHT)
        .padding([7, 10])
        .style(move |_, status| {
            let status = if open {
                button::Status::Hovered
            } else {
                status
            };
            colors.ghost_button(colors.text, status)
        })
        .on_press(Message::Menu(MenuAction::ShowSubmenu(submenu)));
    mouse_area(button)
        .on_enter(Message::Menu(MenuAction::ShowSubmenu(submenu)))
        .into()
}

fn separator(colors: UiColors) -> Element<'static, Message> {
    container(
        container(Space::new())
            .width(Fill)
            .height(1)
            .style(move |_| container::Style::default().background(colors.border)),
    )
    .padding([4, 6])
    .height(SEPARATOR_HEIGHT)
    .into()
}

/// How tall a menu can be in this window.
fn available_height(window: Size) -> f32 {
    (window.height - 2.0 * EDGE_GAP).max(0.0)
}

fn max_scroll(height: f32, window: Size) -> f32 {
    (height - available_height(window)).max(0.0)
}

/// `start`, moved so that `length` from there stays clear of both edges of the window.
fn keep_inside(start: f32, length: f32, window: f32) -> f32 {
    start.clamp(EDGE_GAP, (window - EDGE_GAP - length).max(EDGE_GAP))
}

/// Where a menu `height` tall opens: at the pointer, kept inside the window.
fn menu_position(pointer: Point, window: Size, height: f32) -> Point {
    Point::new(
        keep_inside(pointer.x, MENU_WIDTH, window.width),
        keep_inside(pointer.y, height, window.height),
    )
}

/// Where a submenu `height` tall opens: beside the menu, level with the entry that opens it,
/// `top` below the menu's top, on the left when there is no room on the right.
fn submenu_position(menu: Point, window: Size, top: f32, height: f32) -> Point {
    let right = menu.x + MENU_WIDTH;
    let x = if right + SUBMENU_WIDTH <= window.width {
        right
    } else {
        (menu.x - SUBMENU_WIDTH).max(0.0)
    };
    Point::new(x, keep_inside(menu.y + top, height, window.height))
}

#[cfg(test)]
mod tests {
    use super::*;

    const WINDOW: Size = Size::new(1000.0, 600.0);
    /// As tall as the window in issue #131.
    const SHORT: Size = Size::new(1000.0, 292.0);
    const HEIGHT: f32 = 443.0;
    const SUBMENU_HEIGHT: f32 = 128.0;

    #[test]
    fn the_menu_opens_at_the_pointer() {
        let at = menu_position(Point::new(120.0, 80.0), WINDOW, HEIGHT);
        assert_eq!(at, Point::new(120.0, 80.0));
    }

    #[test]
    fn the_menu_stays_clear_of_the_window_edges() {
        let at = menu_position(Point::new(995.0, 595.0), WINDOW, HEIGHT);
        assert_eq!(
            at,
            Point::new(
                WINDOW.width - EDGE_GAP - MENU_WIDTH,
                WINDOW.height - EDGE_GAP - HEIGHT
            )
        );
        let at = menu_position(Point::ORIGIN, WINDOW, HEIGHT);
        assert_eq!(at, Point::new(EDGE_GAP, EDGE_GAP));
    }

    #[test]
    fn tiny_windows_do_not_produce_negative_positions() {
        let tiny = Size::new(50.0, 50.0);
        let at = menu_position(Point::new(10.0, 10.0), tiny, HEIGHT);
        assert_eq!(at, Point::new(EDGE_GAP, EDGE_GAP));
        assert!(available_height(Size::new(5.0, 5.0)).abs() < f32::EPSILON);
    }

    #[test]
    fn a_menu_taller_than_the_window_stays_inside_and_scrolls() {
        let at = menu_position(Point::new(100.0, 200.0), SHORT, HEIGHT);
        assert!((at.y - EDGE_GAP).abs() < f32::EPSILON);
        assert!(at.y + available_height(SHORT) <= SHORT.height - EDGE_GAP);
        assert!((max_scroll(HEIGHT, SHORT) - 163.0).abs() < f32::EPSILON);
    }

    #[test]
    fn a_menu_that_fits_does_not_scroll() {
        assert!(max_scroll(HEIGHT, WINDOW).abs() < f32::EPSILON);
    }

    #[test]
    fn entries_add_up_their_heights_and_find_the_open_submenu() {
        let colors =
            crate::settings::build(&dropshade_config::Config::default(), false, None).colors;
        let entries = Entries::new(Some(Submenu::Zoom))
            .item(Space::new())
            .submenu(colors, Submenu::Panes)
            .separator(colors)
            .submenu(colors, Submenu::Zoom)
            .item(Space::new());
        let zoom_top = CARD_PADDING + 2.0 * MENU_ITEM_HEIGHT + SEPARATOR_HEIGHT;
        assert_eq!(entries.open, Some((Submenu::Zoom, zoom_top)));
        let height = zoom_top + 2.0 * MENU_ITEM_HEIGHT + CARD_PADDING;
        assert!((entries.height - height).abs() < f32::EPSILON);
    }

    #[test]
    fn submenus_open_to_the_right_level_with_their_item() {
        let at = submenu_position(Point::new(100.0, 50.0), WINDOW, 193.0, SUBMENU_HEIGHT);
        assert_eq!(at, Point::new(100.0 + MENU_WIDTH, 243.0));
    }

    #[test]
    fn the_submenu_flips_to_the_left_at_the_right_edge() {
        let menu = Point::new(WINDOW.width - MENU_WIDTH, 50.0);
        let at = submenu_position(menu, WINDOW, 193.0, SUBMENU_HEIGHT);
        assert!((at.x - (menu.x - SUBMENU_WIDTH)).abs() < f32::EPSILON);
    }

    #[test]
    fn the_submenu_stays_inside_the_window() {
        let menu = Point::new(100.0, EDGE_GAP);
        for top in [-100.0, 100.0, 400.0] {
            let at = submenu_position(menu, SHORT, top, SUBMENU_HEIGHT);
            assert!(at.y >= EDGE_GAP, "{top}");
            assert!(at.y + SUBMENU_HEIGHT <= SHORT.height - EDGE_GAP, "{top}");
        }
    }
}
