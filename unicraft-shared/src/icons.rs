//! Icon and branding rendering helpers for UniCraft workspaces.

use crate::events::WorkspaceType;
use egui::{Color32, Pos2, Rect, Stroke, Ui, Vec2};

const SVG_MCAD: &str = include_str!("../assets/icons/MCAD.svg");
const SVG_ECAD: &str = include_str!("../assets/icons/ECAD.svg");
const SVG_SIM: &str = include_str!("../assets/icons/SIM.svg");
const SVG_CAM: &str = include_str!("../assets/icons/CAM.svg");
const SVG_DATA: &str = include_str!("../assets/icons/Data.svg");
const SVG_TREE: &str = include_str!("../assets/icons/TREE.svg");

fn render_svg_to_color_image(svg_str: &str, width: u32, height: u32) -> Option<egui::ColorImage> {
    let options = resvg::usvg::Options::default();
    let tree = resvg::usvg::Tree::from_str(svg_str, &options).ok()?;
    let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height)?;
    let rwidth = tree.size().width();
    let rheight = tree.size().height();
    let transform = resvg::tiny_skia::Transform::from_scale(
        width as f32 / rwidth,
        height as f32 / rheight,
    );
    resvg::render(&tree, transform, &mut pixmap.as_mut());
    Some(egui::ColorImage::from_rgba_unmultiplied(
        [width as usize, height as usize],
        pixmap.data(),
    ))
}

pub fn get_or_load_icon_texture(
    ctx: &egui::Context,
    workspace: WorkspaceType,
) -> Option<egui::TextureHandle> {
    let texture_key = format!("unicraft_icon_{:?}", workspace);
    let id = egui::Id::new(&texture_key);

    let cached = ctx.data(|d| d.get_temp::<egui::TextureHandle>(id));
    if let Some(handle) = cached {
        return Some(handle);
    }

    let svg_data = match workspace {
        WorkspaceType::MCAD => SVG_MCAD,
        WorkspaceType::ECAD => SVG_ECAD,
        WorkspaceType::SIM => SVG_SIM,
        WorkspaceType::CAM => SVG_CAM,
        WorkspaceType::Data => SVG_DATA,
        WorkspaceType::TREE => SVG_TREE,
    };

    let color_image = render_svg_to_color_image(svg_data, 128, 128)?;
    let handle = ctx.load_texture(&texture_key, color_image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.insert_temp(id, handle.clone()));
    Some(handle)
}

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
        WorkspaceType::MCAD => Color32::from_rgb(0, 162, 232),
        WorkspaceType::ECAD => Color32::from_rgb(64, 140, 240),
        WorkspaceType::SIM => Color32::from_rgb(0, 190, 165),
        WorkspaceType::CAM => Color32::from_rgb(220, 140, 40),
        WorkspaceType::Data => Color32::from_rgb(245, 165, 36),
        WorkspaceType::TREE => Color32::from_rgb(46, 160, 67),
    };

    let stroke_color = if active {
        accent
    } else {
        Color32::from_rgb(180, 190, 205)
    };
    let stroke = Stroke::new(1.8, stroke_color);

    match workspace {
        WorkspaceType::MCAD => {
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
        WorkspaceType::ECAD => {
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
        WorkspaceType::SIM => {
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
        _ => {
            painter.circle_stroke(center, size * 0.8, stroke);
        }
    }
}

pub fn draw_unicraft_mark(ui: &mut Ui, rect: Rect) {
    solidcraft_ui_kit::app_bar::paint_unicraft_mark(ui.painter(), rect.center());
}

pub fn draw_workspace_icon(ui: &mut Ui, workspace: WorkspaceType, rect: Rect, active: bool) {
    if let Some(texture) = get_or_load_icon_texture(ui.ctx(), workspace) {
        let tint = if workspace.is_planned() {
            Color32::from_gray(180)
        } else {
            Color32::WHITE
        };
        ui.painter().image(
            texture.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            tint,
        );
    } else {
        draw_workspace_icon_fallback(ui, workspace, rect, active);
    }
}

pub fn module_switcher_pills(
    active_ws: WorkspaceType,
) -> Vec<solidcraft_ui_kit::app_bar::Pill<'static>> {
    let mut pills = Vec::new();

    for &ws in &WorkspaceType::ALL {
        let is_active = ws == active_ws;

        let (id, icon) = match ws {
            WorkspaceType::MCAD => ("ws:MCAD", "solidcraft"),
            WorkspaceType::ECAD => ("ws:ECAD", "pcbcraft"),
            WorkspaceType::SIM => ("ws:SIM", "fieldcraft"),
            WorkspaceType::CAM => ("ws:CAM", "gear"),
            WorkspaceType::Data => ("ws:Data", "chart"),
            WorkspaceType::TREE => ("ws:TREE", "branch"),
        };

        let stroke = if is_active {
            Some(egui::Stroke::new(1.2, egui::Color32::from_rgb(0, 162, 232)))
        } else {
            Some(egui::Stroke::new(1.0, egui::Color32::from_rgb(50, 58, 76)))
        };

        let tip = match ws {
            WorkspaceType::MCAD => "Switch to MCAD Workspace",
            WorkspaceType::ECAD => "Switch to ECAD Workspace",
            WorkspaceType::SIM => "Switch to SIM Workspace",
            WorkspaceType::CAM => "CAM — Computer-Aided Manufacturing (Planned)",
            WorkspaceType::Data => {
                "Data — Data Analysis & Scientific Visualization (Planned)"
            }
            WorkspaceType::TREE => "TREE — Version Control (Planned)",
        };

        pills.push(solidcraft_ui_kit::app_bar::Pill {
            id,
            icon,
            label: ws.name(),
            labelled: true,
            tip,
            hide_tip: "",
            name: ws.name(),
            hide_name: "",
            fill: if is_active {
                egui::Color32::from_rgb(34, 44, 62)
            } else if ws.is_planned() {
                egui::Color32::from_rgb(20, 24, 32)
            } else {
                egui::Color32::from_rgb(26, 30, 42)
            },
            ink: if is_active {
                egui::Color32::from_rgb(240, 245, 255)
            } else if ws.is_planned() {
                egui::Color32::from_rgb(130, 140, 155)
            } else {
                egui::Color32::from_rgb(180, 190, 205)
            },
            stroke,
        });
    }

    pills
}
