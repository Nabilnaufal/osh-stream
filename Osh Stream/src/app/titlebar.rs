//! Custom Windows-style frameless title bar, caption window controls, rounded window border,
//! and 8-direction resize handles for Osh Stream.

use eframe::egui::{
    self, Align2, Color32, ColorImage, CornerRadius, CursorIcon, FontId, Order, PointerButton,
    Pos2, Rect, ResizeDirection, Sense, Stroke, TextureHandle, TextureOptions, ViewportCommand,
    pos2, vec2,
};

use super::theme::{OVERLAY, TEXT, TEXT_SECONDARY};

/// Height of the custom title bar in logical points.
pub(super) const TITLE_BAR_HEIGHT: f32 = 36.0;
/// Outer corner radius of the frameless window when not maximized.
pub(super) const WINDOW_CORNER_RADIUS: u8 = 12;

/// Width of each Windows caption button (Minimize, Maximize/Restore, Close).
const CAPTION_WIDTH: f32 = 46.0;
const LEFT_PAD: f32 = 12.0;
const ICON_SIZE: f32 = 18.0;
const ICON_TEXT_GAP: f32 = 8.0;

const RESIZE_EDGE: f32 = 5.0;
const RESIZE_CORNER: f32 = 10.0;

/// Windows' close button hover red, and its pressed shade.
const CLOSE_HOVER: Color32 = Color32::from_rgb(0xC4, 0x2B, 0x1C);
const CLOSE_PRESSED: Color32 = Color32::from_rgb(0xAB, 0x22, 0x16);
const CAPTION_PRESSED: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x33);

/// Corner radius of the window frame: 12 px normally, 0 px when maximized so it fits flush.
pub(super) fn window_corner_radius(maximized: bool) -> u8 {
    if maximized { 0 } else { WINDOW_CORNER_RADIUS }
}

/// Lazily uploads the 32x32 app icon for the custom title bar.
pub(super) fn title_icon_texture<'a>(
    ctx: &egui::Context,
    slot: &'a mut Option<TextureHandle>,
) -> &'a TextureHandle {
    slot.get_or_insert_with(|| {
        let image = ColorImage::from_rgba_unmultiplied([32, 32], crate::TRAY_ICON_RGBA);
        ctx.load_texture("title_bar_icon", image, TextureOptions::LINEAR)
    })
}

/// The caption button rectangles, right-aligned in Windows order: Minimize, Maximize, Close.
fn caption_buttons(bar: Rect) -> [(&'static str, Rect, CaptionKind); 3] {
    let button = |left: f32| Rect::from_min_size(pos2(left, bar.top()), vec2(CAPTION_WIDTH, bar.height()));
    let close_left = bar.right() - CAPTION_WIDTH;
    let max_left = close_left - CAPTION_WIDTH;
    let min_left = max_left - CAPTION_WIDTH;
    [
        ("caption_minimize", button(min_left), CaptionKind::Minimize),
        ("caption_maximize", button(max_left), CaptionKind::Maximize),
        ("caption_close", button(close_left), CaptionKind::Close),
    ]
}

/// Paints and handles interaction for the custom Windows-style title bar.
pub(super) fn show_title_bar(
    ui: &mut egui::Ui,
    icon: &TextureHandle,
    maximized: bool,
    focused: bool,
) {
    let rect = ui.max_rect();
    let cy = rect.center().y;
    let ctx = ui.ctx();
    let buttons = caption_buttons(rect);

    // Drag & double-click area spans the title bar up to the caption buttons, inset from the
    // resize border when not maximized so edge resizing never conflicts with dragging.
    let inset = if maximized { 0.0 } else { RESIZE_EDGE };
    let drag_rect = Rect::from_min_max(
        pos2(rect.left() + inset, rect.top() + inset),
        pos2((buttons[0].1.left() - 4.0).max(rect.left() + inset), rect.bottom()),
    );
    let drag_response = ui.interact(drag_rect, ui.scope_id().with("title_bar_drag"), Sense::click_and_drag());
    if drag_response.double_clicked() {
        ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized));
    } else if drag_response.drag_started_by(PointerButton::Primary) {
        ctx.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // Left side: Osh Stream icon + title text.
    let painter = ui.painter();
    let icon_rect = Rect::from_min_size(pos2(rect.left() + LEFT_PAD, cy - ICON_SIZE * 0.5), vec2(ICON_SIZE, ICON_SIZE));
    painter.image(icon.id(), icon_rect, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
    let title_color = if focused { TEXT } else { TEXT_SECONDARY };
    painter.text(
        pos2(icon_rect.right() + ICON_TEXT_GAP, cy),
        Align2::LEFT_CENTER,
        "Osh Stream",
        FontId::proportional(12.5),
        title_color,
    );

    for (id, button_rect, kind) in buttons {
        let response = ui.interact(button_rect, ui.scope_id().with(id), Sense::click());
        let hovered = response.hovered() && ctx.layer_id_at(response.hover_pos().unwrap_or(Pos2::ZERO)).is_none_or(|l| l.order == Order::Background);
        let pressed = response.is_pointer_button_down_on() && hovered;
        if let Some(fill) = caption_fill(kind, hovered, pressed) {
            let corner = if kind == CaptionKind::Close && !maximized {
                CornerRadius { nw: 0, ne: WINDOW_CORNER_RADIUS, sw: 0, se: 0 }
            } else {
                CornerRadius::same(0)
            };
            ui.painter().rect_filled(button_rect, corner, fill);
        }
        let symbol_color = if hovered { Color32::WHITE } else if focused { TEXT } else { TEXT_SECONDARY };
        paint_caption_symbol(ui.painter(), button_rect.center(), kind, maximized, symbol_color);
        if response.clicked() {
            match kind {
                CaptionKind::Minimize => ctx.send_viewport_cmd(ViewportCommand::Minimized(true)),
                CaptionKind::Maximize => ctx.send_viewport_cmd(ViewportCommand::Maximized(!maximized)),
                CaptionKind::Close => ctx.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum CaptionKind {
    Minimize,
    Maximize,
    Close,
}

/// The fill behind a caption button, if it is lit at all.
fn caption_fill(kind: CaptionKind, hovered: bool, pressed: bool) -> Option<Color32> {
    if !hovered {
        return None;
    }
    Some(match kind {
        CaptionKind::Close if pressed => CLOSE_PRESSED,
        CaptionKind::Close => CLOSE_HOVER,
        _ if pressed => CAPTION_PRESSED,
        _ => OVERLAY,
    })
}

fn paint_caption_symbol(painter: &egui::Painter, c: Pos2, kind: CaptionKind, maximized: bool, color: Color32) {
    let stroke = Stroke::new(1.1, color);
    match kind {
        CaptionKind::Minimize => {
            painter.line_segment([pos2(c.x - 5.0, c.y), pos2(c.x + 5.0, c.y)], stroke);
        }
        CaptionKind::Maximize if !maximized => {
            let rect = Rect::from_center_size(c, vec2(9.0, 9.0));
            painter.rect_stroke(rect, 0.0, stroke, egui::StrokeKind::Inside);
        }
        CaptionKind::Maximize => {
            // Restore: two overlapping window outlines.
            let front = Rect::from_center_size(c + vec2(1.5, 1.5), vec2(7.0, 7.0));
            let back = Rect::from_center_size(c - vec2(1.5, 1.5), vec2(7.0, 7.0));
            painter.rect_stroke(front, 0.0, stroke, egui::StrokeKind::Inside);
            painter.line_segment([back.left_top(), back.right_top()], stroke);
            painter.line_segment([back.left_top(), back.left_bottom()], stroke);
            painter.line_segment([back.left_top() + vec2(2.0, 0.0), back.right_top() + vec2(2.0, 0.0)], stroke);
        }
        CaptionKind::Close => {
            painter.line_segment([c + vec2(-4.5, -4.5), c + vec2(4.5, 4.5)], stroke);
            painter.line_segment([c + vec2(-4.5, 4.5), c + vec2(4.5, -4.5)], stroke);
        }
    }
}

/// Paints the subtle 1 px outer window hairline around the rounded window when not maximized.
pub(super) fn paint_window_border(ui: &egui::Ui, window_rect: Rect, maximized: bool) {
    if maximized {
        return;
    }
    // Subtle 1 px border: rgba(255, 255, 255, 0.08).
    let stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 20));
    ui.painter().rect_stroke(
        window_rect,
        CornerRadius::same(WINDOW_CORNER_RADIUS),
        stroke,
        egui::StrokeKind::Inside,
    );
}

/// Detects pointer hover/press along the outer edges and corners of the frameless window and
/// triggers native OS resizing (`ViewportCommand::BeginResize`) in all 8 directions.
pub(super) fn handle_window_resize(ctx: &egui::Context, window_rect: Rect) {
    // Do not disturb an internal drag (slider, preview layer, etc.).
    if ctx.dragged_id().is_some() {
        return;
    }
    let (hover_pos, primary_pressed) = ctx.input(|i| (i.pointer.hover_pos(), i.pointer.primary_pressed()));
    let Some(pos) = hover_pos else { return };
    if ctx.layer_id_at(pos).is_some_and(|l| l.order != Order::Background) {
        return;
    }
    let Some(dir) = resize_direction(window_rect, pos) else { return };
    ctx.set_cursor_icon(resize_cursor(dir));
    if primary_pressed {
        ctx.send_viewport_cmd(ViewportCommand::BeginResize(dir));
    }
}

/// Which outer edge or corner of `rect` contains `pos`, if any.
pub(super) fn resize_direction(rect: Rect, pos: Pos2) -> Option<ResizeDirection> {
    if !rect.contains(pos) {
        return None;
    }
    let near_left = pos.x - rect.left() <= RESIZE_EDGE;
    let near_right = rect.right() - pos.x <= RESIZE_EDGE;
    let near_top = pos.y - rect.top() <= RESIZE_EDGE;
    let near_bottom = rect.bottom() - pos.y <= RESIZE_EDGE;

    let corner_left = pos.x - rect.left() <= RESIZE_CORNER;
    let corner_right = rect.right() - pos.x <= RESIZE_CORNER;
    let corner_top = pos.y - rect.top() <= RESIZE_CORNER;
    let corner_bottom = rect.bottom() - pos.y <= RESIZE_CORNER;

    if (near_top && corner_left) || (near_left && corner_top) {
        Some(ResizeDirection::NorthWest)
    } else if (near_top && corner_right) || (near_right && corner_top) {
        Some(ResizeDirection::NorthEast)
    } else if (near_bottom && corner_left) || (near_left && corner_bottom) {
        Some(ResizeDirection::SouthWest)
    } else if (near_bottom && corner_right) || (near_right && corner_bottom) {
        Some(ResizeDirection::SouthEast)
    } else if near_top {
        Some(ResizeDirection::North)
    } else if near_bottom {
        Some(ResizeDirection::South)
    } else if near_left {
        Some(ResizeDirection::West)
    } else if near_right {
        Some(ResizeDirection::East)
    } else {
        None
    }
}

fn resize_cursor(dir: ResizeDirection) -> CursorIcon {
    match dir {
        ResizeDirection::North | ResizeDirection::South => CursorIcon::ResizeVertical,
        ResizeDirection::East | ResizeDirection::West => CursorIcon::ResizeHorizontal,
        ResizeDirection::NorthWest | ResizeDirection::SouthEast => CursorIcon::ResizeNwSe,
        ResizeDirection::NorthEast | ResizeDirection::SouthWest => CursorIcon::ResizeNeSw,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn corner_radius_squares_off_when_maximized() {
        assert_eq!(window_corner_radius(false), WINDOW_CORNER_RADIUS);
        assert_eq!(window_corner_radius(true), 0);
    }

    #[test]
    fn caption_buttons_are_right_aligned_and_full_height() {
        let bar = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, TITLE_BAR_HEIGHT));
        let buttons = caption_buttons(bar);
        assert_eq!(buttons[0].2, CaptionKind::Minimize);
        assert_eq!(buttons[1].2, CaptionKind::Maximize);
        assert_eq!(buttons[2].2, CaptionKind::Close);
        assert_eq!(buttons[2].1.right(), 1000.0);
        assert_eq!(buttons[2].1.width(), CAPTION_WIDTH);
        assert_eq!(buttons[1].1.right(), buttons[2].1.left());
        assert_eq!(buttons[0].1.right(), buttons[1].1.left());
        assert!(buttons.iter().all(|(_, rect, _)| rect.height() == TITLE_BAR_HEIGHT && rect.top() == 0.0));
    }

    #[test]
    fn caption_buttons_light_on_hover_and_close_turns_red() {
        assert_eq!(caption_fill(CaptionKind::Minimize, false, false), None);
        assert_eq!(caption_fill(CaptionKind::Maximize, false, false), None);
        assert_eq!(caption_fill(CaptionKind::Close, false, false), None);
        assert_eq!(caption_fill(CaptionKind::Minimize, true, false), Some(OVERLAY));
        assert_eq!(caption_fill(CaptionKind::Maximize, true, true), Some(CAPTION_PRESSED));
        assert_eq!(caption_fill(CaptionKind::Close, true, false), Some(CLOSE_HOVER));
        assert_eq!(caption_fill(CaptionKind::Close, true, true), Some(CLOSE_PRESSED));
    }

    #[test]
    fn resize_direction_covers_all_eight_edges_and_corners() {
        let r = Rect::from_min_size(pos2(0.0, 0.0), vec2(1000.0, 700.0));
        assert_eq!(resize_direction(r, pos2(2.0, 2.0)), Some(ResizeDirection::NorthWest));
        assert_eq!(resize_direction(r, pos2(8.0, 2.0)), Some(ResizeDirection::NorthWest));
        assert_eq!(resize_direction(r, pos2(998.0, 2.0)), Some(ResizeDirection::NorthEast));
        assert_eq!(resize_direction(r, pos2(2.0, 698.0)), Some(ResizeDirection::SouthWest));
        assert_eq!(resize_direction(r, pos2(998.0, 698.0)), Some(ResizeDirection::SouthEast));
        assert_eq!(resize_direction(r, pos2(500.0, 2.0)), Some(ResizeDirection::North));
        assert_eq!(resize_direction(r, pos2(500.0, 698.0)), Some(ResizeDirection::South));
        assert_eq!(resize_direction(r, pos2(2.0, 350.0)), Some(ResizeDirection::West));
        assert_eq!(resize_direction(r, pos2(998.0, 350.0)), Some(ResizeDirection::East));
        // Interior and outside: no resize.
        assert_eq!(resize_direction(r, pos2(500.0, 350.0)), None);
        assert_eq!(resize_direction(r, pos2(982.0, 18.0)), None, "caption buttons are clear of the resize zone");
        assert_eq!(resize_direction(r, pos2(-2.0, 10.0)), None);
    }
}
