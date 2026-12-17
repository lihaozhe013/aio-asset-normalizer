//! Layout helpers for the two-column right inspector.
//!
//! The inspector splits into a fixed navigation column and a scrollable detail
//! column. Sections are chosen from the navigation list instead of being
//! stacked as collapsed headers, so controls stay visible after one click.

use crate::modules::ui::theme;
use three_d::egui::{
    pos2, Align2, CornerRadius, CursorIcon, FontId, Frame, Grid, Id, Margin, Panel, Rect, RichText,
    ScrollArea, Sense, Ui, Vec2, WidgetInfo, WidgetType,
};

/// Width of the navigation column in logical points.
pub const NAV_WIDTH: f32 = 136.0;

/// One selectable entry in the inspector navigation column.
pub struct NavEntry {
    /// Phosphor icon glyph shown before the label.
    pub icon: &'static str,
    pub label: String,
    /// Optional trailing count or state marker.
    pub badge: Option<String>,
    pub enabled: bool,
    /// Tooltip explaining why the entry is unavailable.
    pub hint: Option<String>,
}

/// Render the navigation column and the active detail section.
///
/// Returns the index of a newly clicked navigation entry, if any. The caller
/// owns selection state so pages can map entries onto their own section enums.
pub fn show(
    ui: &mut Ui,
    id_salt: &'static str,
    entries: &[NavEntry],
    selected: usize,
    detail: impl FnOnce(&mut Ui),
) -> Option<usize> {
    let mut clicked = None;
    Panel::left(Id::new((id_salt, "nav")))
        .resizable(false)
        .exact_size(NAV_WIDTH)
        .frame(
            Frame::NONE
                .fill(theme::CARD)
                .inner_margin(Margin::symmetric(8, 10)),
        )
        .show_inside(ui, |ui| {
            ScrollArea::vertical()
                .id_salt((id_salt, "nav_list"))
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 3.0);
                    for (index, entry) in entries.iter().enumerate() {
                        if nav_item(ui, entry, index == selected) {
                            clicked = Some(index);
                        }
                    }
                });
        });

    ScrollArea::vertical()
        .id_salt((id_salt, "detail", selected))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            Frame::NONE
                .inner_margin(Margin::symmetric(12, 10))
                .show(ui, |ui| {
                    ui.set_min_width(ui.available_width());
                    detail(ui);
                });
        });
    clicked
}

fn nav_item(ui: &mut Ui, entry: &NavEntry, selected: bool) -> bool {
    let size = Vec2::new(ui.available_width(), 30.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    let enabled = entry.enabled;
    let hovered = enabled && response.hovered();
    let painter = ui.painter_at(rect);

    if selected {
        painter.rect_filled(rect, CornerRadius::same(5), theme::accent_dim());
        let bar = Rect::from_min_max(
            pos2(rect.min.x + 1.0, rect.min.y + 6.0),
            pos2(rect.min.x + 3.5, rect.max.y - 6.0),
        );
        painter.rect_filled(bar, CornerRadius::same(2), theme::ACCENT);
    } else if hovered {
        painter.rect_filled(rect, CornerRadius::same(5), theme::RAISED);
    }

    let icon_color = if selected {
        theme::ACCENT
    } else if hovered {
        theme::TEXT
    } else {
        theme::TEXT_MUTED
    };
    let label_color = if selected || hovered {
        theme::TEXT
    } else {
        theme::TEXT_MUTED
    };
    let center_y = rect.center().y;
    painter.text(
        pos2(rect.min.x + 12.0, center_y),
        Align2::LEFT_CENTER,
        entry.icon,
        FontId::proportional(15.0),
        icon_color,
    );
    painter.text(
        pos2(rect.min.x + 33.0, center_y),
        Align2::LEFT_CENTER,
        &entry.label,
        FontId::proportional(13.0),
        label_color,
    );
    if let Some(badge) = entry.badge.as_ref() {
        painter.text(
            pos2(rect.max.x - 10.0, center_y),
            Align2::RIGHT_CENTER,
            badge,
            FontId::proportional(11.0),
            theme::TEXT_MUTED,
        );
    }

    if hovered {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let label = entry.label.clone();
    response.widget_info(|| {
        WidgetInfo::selected(WidgetType::SelectableLabel, enabled, selected, &label)
    });
    let response = if let Some(hint) = entry.hint.as_ref() {
        response.on_hover_text(hint)
    } else {
        response
    };
    enabled && response.clicked()
}

/// Draw the title block shown at the top of a detail section.
pub fn detail_header(ui: &mut Ui, title: &str, subtitle: Option<&str>) {
    ui.label(RichText::new(title).size(17.0).strong().color(theme::TEXT));
    if let Some(subtitle) = subtitle {
        ui.add_space(2.0);
        hint(ui, subtitle);
    }
    ui.add_space(6.0);
    ui.separator();
    ui.add_space(6.0);
}

/// Draw a labeled group heading inside a detail section.
pub fn group_title(ui: &mut Ui, title: &str) {
    ui.add_space(4.0);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        let (rect, _) = ui.allocate_exact_size(Vec2::new(2.5, 12.0), Sense::hover());
        ui.painter()
            .rect_filled(rect, CornerRadius::same(1), theme::ACCENT);
        ui.label(RichText::new(title).size(13.0).strong().color(theme::TEXT));
    });
    ui.add_space(2.0);
}

/// Draw a labeled group heading followed by its controls.
pub fn group(ui: &mut Ui, title: &str, add_contents: impl FnOnce(&mut Ui)) {
    group_title(ui, title);
    add_contents(ui);
    ui.add_space(8.0);
}

/// Draw secondary explanatory text.
pub fn hint(ui: &mut Ui, text: &str) {
    ui.label(RichText::new(text).size(12.0).color(theme::TEXT_MUTED));
}

/// Draw a compact two-column label/value grid.
pub fn key_value_grid(ui: &mut Ui, id_salt: &str, rows: &[(String, String)]) {
    Grid::new(id_salt)
        .num_columns(2)
        .spacing(Vec2::new(14.0, 4.0))
        .show(ui, |ui| {
            for (label, value) in rows {
                ui.label(RichText::new(label).color(theme::TEXT_MUTED));
                ui.label(RichText::new(value).color(theme::TEXT));
                ui.end_row();
            }
        });
}

impl NavEntry {
    /// Convenience constructor for an always-enabled navigation entry.
    pub fn enabled(icon: &'static str, label: String) -> Self {
        Self {
            icon,
            label,
            badge: None,
            enabled: true,
            hint: None,
        }
    }
}
