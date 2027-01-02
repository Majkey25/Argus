//! Context menus opened with the keyboard, by the row they belong to instead
//! of at the pointer.
use super::*;
use gpui_kit::gpui::Keystroke;

/// How far the menu starts from the row's leading edge, clear of the mark of
/// the selected row.
const INDENT: f32 = 24.;

/// Whether a key asks for a context menu, as it does throughout Windows: the
/// Menu key or Shift+F10.
pub(in crate::frontend) fn asks_for_menu(stroke: &Keystroke) -> bool {
    let m = stroke.modifiers;
    let others = m.control || m.alt || m.platform || m.function;
    match stroke.key.as_str() {
        "menu" => !others && !m.shift,
        "f10" => !others && m.shift,
        _ => false,
    }
}

/// Whether a key moves the focus on: Tab or Shift+Tab.
fn moves_focus(stroke: &Keystroke) -> bool {
    let m = stroke.modifiers;
    stroke.key == "tab" && !(m.control || m.alt || m.platform || m.function)
}

/// Where a menu `height` px tall opens for `row`: under it, or over it where
/// the window has no room below, so that the row stays in view. With room for
/// neither it moves up from under the row as far as it must.
fn beside_row(
    row: Bounds<Pixels>,
    height: Pixels,
    viewport: Size<Pixels>,
    right_to_left: bool,
) -> Point<Pixels> {
    let x = if right_to_left {
        row.right() - px(INDENT)
    } else {
        row.left() + px(INDENT)
    };
    let lowest = viewport.height - px(MARGIN) - height;
    let y = if row.bottom() <= lowest {
        row.bottom()
    } else if row.top() - height >= px(MARGIN) {
        row.top() - height
    } else {
        lowest.max(px(MARGIN))
    };
    point(x, y)
}

impl Desktop {
    /// Tab over an open menu, drop-down or the History page's list of readings
    /// closes it, and the focus goes back to what opened it. Left alone the
    /// window's own Tab would take it to a control behind the menu, which would
    /// stay open and have nothing to give back. Whether it did.
    pub(in crate::frontend) fn close_menu_on_tab(
        &mut self,
        stroke: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if !moves_focus(stroke) {
            return false;
        }
        if self.overlay.popup.is_some() {
            self.close_menu(window, cx);
            return true;
        }
        if self.overlay.select.is_some() {
            self.close_select();
            window.refresh();
            cx.notify();
            return true;
        }
        self.nav.page == Page::History
            && self.overlay.modal.is_none()
            && self.history_close_chooser(window, cx)
    }

    /// Opens the menu of the row at `index` by the row, scrolling a row out of
    /// view into it first.
    pub(in crate::frontend) fn open_row_menu_from_keys(
        &mut self,
        index: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let (Some(row), Some(key)) = (
            self.revealed_row_bounds(index, cx),
            self.process.rows.get(index).map(|row| row.key.clone()),
        ) else {
            return;
        };
        self.bring_into_view(key, ScrollStrategy::Nearest, false, cx);
        self.open_row_menu(index, window, cx);
        self.place_menu_by(row, window, cx);
    }

    /// Moves the menu that has just opened from the pointer to `row`.
    pub(in crate::frontend) fn place_menu_by(
        &mut self,
        row: Bounds<Pixels>,
        window: &Window,
        cx: &App,
    ) {
        if let Some(popup) = &mut self.overlay.popup {
            popup.position = beside_row(
                row,
                measure(&popup.items, window, cx).size.height,
                window.viewport_size(),
                gpui_kit::gpui::is_right_to_left_interface(),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{MARGIN, asks_for_menu, beside_row, moves_focus};
    use gpui_kit::gpui::{Bounds, Keystroke, point, px, size};

    #[test]
    fn only_the_menu_key_and_shift_f10_ask_for_a_menu() {
        let asks = |keys| asks_for_menu(&Keystroke::parse(keys).unwrap());
        assert!(asks("menu"));
        assert!(asks("shift-f10"));
        for keys in [
            "f10",
            "ctrl-f10",
            "ctrl-shift-f10",
            "shift-menu",
            "alt-menu",
            "m",
        ] {
            assert!(!asks(keys), "{keys}");
        }
    }

    #[test]
    fn tab_moves_the_focus_and_ctrl_tab_the_page() {
        let moves = |keys| moves_focus(&Keystroke::parse(keys).unwrap());
        assert!(moves("tab"));
        assert!(moves("shift-tab"));
        for keys in ["ctrl-tab", "ctrl-shift-tab", "alt-tab", "t"] {
            assert!(!moves(keys), "{keys}");
        }
    }

    #[test]
    fn the_menu_opens_under_its_row_or_over_it_near_the_bottom() {
        let viewport = size(px(1000.), px(600.));
        let row = |top| Bounds::new(point(px(200.), px(top)), size(px(700.), px(30.)));
        assert_eq!(
            beside_row(row(100.), px(300.), viewport, false),
            point(px(224.), px(130.))
        );
        assert_eq!(
            beside_row(row(500.), px(300.), viewport, false),
            point(px(224.), px(200.))
        );
        // No room on either side: its lower edge at the window's margin.
        assert_eq!(
            beside_row(row(250.), px(400.), viewport, false),
            point(px(224.), px(192.))
        );
        assert_eq!(
            beside_row(row(250.), px(900.), viewport, false),
            point(px(224.), px(MARGIN))
        );
        assert_eq!(
            beside_row(row(100.), px(300.), viewport, true),
            point(px(876.), px(130.))
        );
    }
}
