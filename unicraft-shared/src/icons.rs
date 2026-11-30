//! Icon and branding rendering helpers for UniCraft workspaces.

use crate::events::WorkspaceType;
use egui::{Color32, Pos2, Rect, Stroke, Ui, Vec2};

pub fn draw_workspace_icon_fallback(
    ui: &mut Ui,
    workspace: WorkspaceType,
    rect: Rect,
    active: bool,
) {
    let painter = ui.painter();
    let center = rect.center();
    let size = rect.width().min(rect.height()) * 0.4;

    let accent = match workspace {
        WorkspaceType::SolidCraft => Color32::from_rgb(0, 162, 232),
        WorkspaceType::PcbCraft => Color32::from_rgb(64, 140, 240),
        WorkspaceType::FieldCraft => Color32::from_rgb(0, 190, 165),
    };

    let stroke_color = if active {
        accent
    } else {
        Color32::from_rgb(180, 190, 205)
    };
    let stroke = Stroke::new(1.8, stroke_color);

    match workspace {
        WorkspaceType::SolidCraft => {
            let top = Pos2::new(center.x, center.y - size);
            let right = Pos2::new(center.x + size * 0.866, center.y - size * 0.5);
            let bottom_right = Pos2::new(center.x + size * 0.866, center.y + size * 0.5);
            let bottom = Pos2::new(center.x, center.y + size);
            let bottom_left = Pos2::new(center.x - size * 0.866, center.y + size * 0.5);
            let left = Pos2::new(center.x - size * 0.866, center.y - size * 0.5);

            painter.line_segment([top, right], stroke);
            painter.line_segment([right, bottom_right], stroke);
            painter.line_segment([bottom_right, bottom], stroke);
            painter.line_segment([bottom, bottom_left], stroke);
            painter.line_segment([bottom_left, left], stroke);
            painter.line_segment([left, top], stroke);

            painter.line_segment([center, top], stroke);
            painter.line_segment([center, bottom_right], stroke);
            painter.line_segment([center, bottom_left], stroke);
        }
        WorkspaceType::PcbCraft => {
            let chip_rect = Rect::from_center_size(center, Vec2::splat(size * 1.3));
            painter.rect_stroke(chip_rect, 2.0, stroke, egui::StrokeKind::Outside);

            let pin_len = size * 0.35;
            for i in [-0.3, 0.3] {
                let p1 = Pos2::new(chip_rect.min.x - pin_len, center.y + i * size);
                let p2 = Pos2::new(chip_rect.min.x, center.y + i * size);
                painter.line_segment([p1, p2], stroke);

                let p3 = Pos2::new(chip_rect.max.x, center.y + i * size);
                let p4 = Pos2::new(chip_rect.max.x + pin_len, center.y + i * size);
                painter.line_segment([p3, p4], stroke);
            }

            let dot_pos = Pos2::new(chip_rect.min.x + size * 0.3, chip_rect.min.y + size * 0.3);
            painter.circle_filled(dot_pos, 2.0, stroke_color);
        }
        WorkspaceType::FieldCraft => {
            let p1 = Pos2::new(center.x, center.y - size);
            let p2 = Pos2::new(center.x + size * 0.9, center.y + size * 0.7);
            let p3 = Pos2::new(center.x - size * 0.9, center.y + size * 0.7);

            painter.line_segment([p1, p2], stroke);
            painter.line_segment([p2, p3], stroke);
            painter.line_segment([p3, p1], stroke);

            painter.circle_filled(p1, 2.5, stroke_color);
            painter.circle_filled(p2, 2.5, stroke_color);
            painter.circle_filled(p3, 2.5, stroke_color);
            painter.circle_filled(center, 2.0, stroke_color);

            let thin_stroke = Stroke::new(1.0, stroke_color.linear_multiply(0.6));
            painter.line_segment([p1, center], thin_stroke);
            painter.line_segment([p2, center], thin_stroke);
            painter.line_segment([p3, center], thin_stroke);
        }
    }
}

pub fn draw_unicraft_mark(ui: &mut Ui, rect: Rect) {
    solidcraft_ui_kit::app_bar::paint_unicraft_mark(ui.painter(), rect.center());
}

pub fn draw_workspace_icon(ui: &mut Ui, workspace: WorkspaceType, rect: Rect, _active: bool) {
    let painter = ui.painter();
    let center = rect.center();
    let side = rect.width().min(rect.height());

    match workspace {
        WorkspaceType::SolidCraft => {
            solidcraft_ui_kit::app_bar::paint_solidcraft_mark(painter, center);
        }
        WorkspaceType::PcbCraft => {
            solidcraft_ui_kit::app_bar::paint_pcbcraft_mark(painter, center, side);
        }
        WorkspaceType::FieldCraft => {
            solidcraft_ui_kit::app_bar::paint_fieldcraft_mark(painter, center);
        }
    }
}

pub fn module_switcher_pills(
    active_ws: WorkspaceType,
) -> Vec<solidcraft_ui_kit::app_bar::Pill<'static>> {
    let mut pills = Vec::new();

    for &ws in &WorkspaceType::ALL {
        let is_active = ws == active_ws;

        let (id, icon) = match ws {
            WorkspaceType::SolidCraft => ("ws:SolidCraft", "solidcraft"),
            WorkspaceType::PcbCraft => ("ws:PCBCraft", "pcbcraft"),
            WorkspaceType::FieldCraft => ("ws:FieldCraft", "fieldcraft"),
        };

        let stroke = if is_active {
            Some(egui::Stroke::new(1.2, egui::Color32::from_rgb(0, 162, 232)))
        } else {
            Some(egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 58, 76)))
        };

        pills.push(solidcraft_ui_kit::app_bar::Pill {
            id,
            icon,
            label: ws.name(),
            labelled: true,
            tip: match ws {
                WorkspaceType::SolidCraft => "Switch to SolidCraft MCAD Workspace",
                WorkspaceType::PcbCraft => "Switch to PCBCraft ECAD Workspace",
                WorkspaceType::FieldCraft => "Switch to FieldCraft SIMS Workspace",
            },
            hide_tip: "",
            name: ws.name(),
            hide_name: "",
            fill: if is_active {
                egui::Color32::from_rgb(34, 44, 62)
            } else {
                egui::Color32::from_rgb(26, 30, 42)
            },
            ink: if is_active {
                egui::Color32::from_rgb(240, 245, 255)
            } else {
                egui::Color32::from_rgb(180, 190, 205)
            },
            stroke,
        });
    }

    pills
}
