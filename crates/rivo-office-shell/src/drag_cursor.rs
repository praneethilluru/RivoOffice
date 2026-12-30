// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (c) Praneeth Reddy
//! A drag in the document area keeps the cursor it started with, on the three screens (K0142, `tasks/doc/test-design/K0142-cursor.md`
//! C4, T32): Word, Excel and PowerPoint keep the cursor of the place pressed while the button is down (a heading dragged over the cells
//! keeps the heading's arrow, a column's border dragged keeps the sizing arrows, the selection bar dragged over the text keeps its
//! arrow; measured, T27 `D` rows), and show the place's cursor again when the button is let go.
//!
//! `element`, in the editor's root, records at a left press in the document area the cursor the window showed there, and forgets it at
//! the release. While it is kept, it asks for it over the whole window, so the places the mouse passes do not change it.
//! A drag that has a cursor of its own (a sheet's cells moved or copied, the fill handle with Ctrl: `CursorPlace::CellsMoving` and the
//! rest) says so with `set`, and that one is kept from then on.

use std::cell::Cell;
use std::rc::Rc;

use gpui_kit::*;

/// The cursor of the drag under way, if one is (shared by the editor's root and the element that asks for it),
/// plus the last live pointer position (used for the floating Pen/Highlighter/Eraser tool cursor badge).
#[derive(Clone, Default)]
pub struct DragCursor {
    style: Rc<Cell<Option<CursorStyle>>>,
    pointer: Rc<Cell<Option<Point<Pixels>>>>,
}

impl DragCursor {
    /// A left press in `area` (the document area): the cursor shown there is kept until the release.
    fn press(&self, window: &Window, event: &MouseDownEvent, area: Option<Bounds<Pixels>>) {
        let inside = event.button == MouseButton::Left && area.is_some_and(|a| a.contains(&event.position));
        self.style.set(inside.then(|| window.requested_cursor_style()));
    }

    /// The button let go: the cursor of the place under the mouse again.
    pub fn release(&self) {
        self.style.set(None);
    }

    /// A drag whose own cursor is `style` (only while a drag is under way: nothing otherwise).
    pub fn set(&self, style: CursorStyle) {
        if self.style.get().is_some() {
            self.style.set(Some(style));
        }
    }

    /// The cursor kept now.
    pub fn kept(&self) -> Option<CursorStyle> {
        self.style.get()
    }

    /// Latest tracked window pointer position (if inside the window).
    pub fn pointer_pos(&self) -> Option<Point<Pixels>> {
        self.pointer.get()
    }

    /// Same as [`element`], plus live pointer tracking & optional crosshair cursor when an ink tool is active.
    pub fn element_with_ink(&self, area: Option<Bounds<Pixels>>, ink_active: bool) -> AnyElement {
        let kept = self.clone();
        canvas(
            |_, _, _| {},
            move |_, _, window, _| {
                let pressed = kept.clone();
                window.on_mouse_event(move |event: &MouseDownEvent, phase, window, _| {
                    if phase == DispatchPhase::Capture {
                        pressed.press(window, event, area);
                    }
                });
                let released = kept.clone();
                window.on_mouse_event(move |_: &MouseUpEvent, phase, _, _| {
                    if phase == DispatchPhase::Capture {
                        released.release();
                    }
                });
                let forget = kept.clone();
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, _| {
                    if phase == DispatchPhase::Capture {
                        if event.pressed_button.is_none() {
                            forget.release();
                        }
                        if ink_active {
                            forget.pointer.set(Some(event.position));
                            if area.is_some_and(|a| a.contains(&event.position)) {
                                window.refresh();
                            }
                        } else if forget.pointer.get().is_some() {
                            forget.pointer.set(None);
                        }
                    }
                });
                if let Some(style) = kept.kept() {
                    window.set_window_cursor_style(style);
                } else if ink_active && kept.pointer.get().is_some_and(|pos| area.is_some_and(|a| a.contains(&pos))) {
                    window.set_window_cursor_style(CursorStyle::Crosshair);
                }
            },
        )
        .absolute()
        .size_0()
        .into_any_element()
    }

    /// Backwards-compatible entry point (no ink cursor badge tracking).
    #[allow(dead_code)]
    pub fn element(&self, area: Option<Bounds<Pixels>>) -> AnyElement {
        self.element_with_ink(area, false)
    }
}

#[cfg(test)]
mod tests {
    use super::DragCursor;
    use gpui_kit::CursorStyle;

    #[test]
    fn set_only_while_a_drag_is_under_way() {
        let d = DragCursor::default();
        d.set(CursorStyle::ClosedHand);
        assert_eq!(d.kept(), None);
        d.style.set(Some(CursorStyle::OpenHand));
        d.set(CursorStyle::ClosedHand);
        assert_eq!(d.kept(), Some(CursorStyle::ClosedHand));
        d.release();
        assert_eq!(d.kept(), None);
    }
}
