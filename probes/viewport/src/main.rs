// SPDX-License-Identifier: MPL-2.0
#![forbid(unsafe_code)]

use eframe::egui::{self, Color32, Pos2, Rect, Stroke};
use librecad3d_geometry::{box_triangles_mm, Triangle};

const TITLE: &str = "3DLibreCAD - Prueba de visor";
const CENTER: [f64; 3] = [10.0, 15.0, 20.0];

struct Projected {
    index: usize,
    points: [Pos2; 3],
    depth: f32,
    shade: u8,
}

fn edge(a: Pos2, b: Pos2, p: Pos2) -> f32 {
    (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x)
}

fn contains(points: [Pos2; 3], p: Pos2) -> bool {
    let [a, b, c] = points;
    edge(a, b, p) <= 0.0 && edge(b, c, p) <= 0.0 && edge(c, a, p) <= 0.0
}

fn project(point: [f64; 3], yaw: f32, pitch: f32, rect: Rect) -> (Pos2, f32) {
    let x = (point[0] - CENTER[0]) as f32;
    let y = (point[1] - CENTER[1]) as f32;
    let z = (point[2] - CENTER[2]) as f32;
    let (sy, cy) = yaw.sin_cos();
    let (sp, cp) = pitch.sin_cos();
    let rx = cy * x + sy * z;
    let rz = -sy * x + cy * z;
    let ry = cp * y - sp * rz;
    let depth = sp * y + cp * rz;
    let scale = rect.width().min(rect.height()) / 85.0;
    (rect.center() + egui::vec2(rx * scale, -ry * scale), depth)
}

fn visible_mesh(triangles: &[Triangle], yaw: f32, pitch: f32, rect: Rect) -> Vec<Projected> {
    let mut result = Vec::new();
    for (index, triangle) in triangles.iter().enumerate() {
        let [a, b, c] = triangle.map(|p| project(p, yaw, pitch, rect));
        let points = [a.0, b.0, c.0];
        if edge(points[0], points[1], points[2]) >= -0.01 {
            continue;
        }
        let depth = (a.1 + b.1 + c.1) / 3.0;
        let shade = (155.0 + depth.clamp(-30.0, 30.0) * 2.0) as u8;
        result.push(Projected {
            index,
            points,
            depth,
            shade,
        });
    }
    result.sort_by(|a, b| a.depth.total_cmp(&b.depth));
    result
}

struct Probe {
    triangles: [Triangle; 12],
    yaw: f32,
    pitch: f32,
    selected: Option<usize>,
    ready: bool,
    last_layout: Option<[i32; 4]>,
}

impl eframe::App for Probe {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::TopBottomPanel::top("instructions").show(ctx, |ui| {
            ui.heading("3DLibreCAD · Visor experimental");
            ui.label("Arrastrá para girar · Clic para seleccionar · Esc para salir");
            ui.label(match self.selected {
                Some(index) => format!("Triángulo seleccionado: {}", index + 1),
                None => "Caja OCCT: 20 × 30 × 40 mm".to_owned(),
            });
        });
        egui::CentralPanel::default().show(ctx, |ui| {
            let (response, painter) =
                ui.allocate_painter(ui.available_size(), egui::Sense::click_and_drag());
            let rect = response.rect;
            let scale = ctx.pixels_per_point();
            let layout = [
                (rect.width() * scale).round() as i32,
                (rect.height() * scale).round() as i32,
                (rect.center().x * scale).round() as i32,
                (rect.center().y * scale).round() as i32,
            ];
            if self.last_layout != Some(layout) {
                println!(
                    "VIEWPORT_LAYOUT {scale:.2} {} {} {} {}",
                    layout[0], layout[1], layout[2], layout[3]
                );
                self.last_layout = Some(layout);
            }
            if response.dragged() {
                let delta = response.drag_delta();
                self.yaw = (self.yaw + delta.x * 0.01).rem_euclid(std::f32::consts::TAU);
                self.pitch = (self.pitch + delta.y * 0.01).clamp(-1.5, 1.5);
                if delta.length_sq() > 0.0 {
                    println!("VIEWPORT_ROTATED");
                }
            }
            let visible = visible_mesh(&self.triangles, self.yaw, self.pitch, rect);
            if response.clicked() {
                self.selected = response.interact_pointer_pos().and_then(|point| {
                    visible
                        .iter()
                        .rev()
                        .find(|t| contains(t.points, point))
                        .map(|t| t.index)
                });
                if let Some(index) = self.selected {
                    println!("VIEWPORT_PICKED {index}");
                }
            }
            painter.rect_filled(rect, 0.0, Color32::from_rgb(23, 29, 40));
            for triangle in &visible {
                let fill = if self.selected == Some(triangle.index) {
                    Color32::from_rgb(255, 181, 77)
                } else {
                    Color32::from_rgb(58, triangle.shade, 222)
                };
                painter.add(egui::Shape::convex_polygon(
                    triangle.points.to_vec(),
                    fill,
                    Stroke::new(1.0, Color32::from_rgb(31, 67, 98)),
                ));
            }
            if !self.ready && !visible.is_empty() {
                println!("VIEWPORT_READY triangles={}", self.triangles.len());
                self.ready = true;
            }
        });
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

fn main() -> eframe::Result {
    let options = eframe::NativeOptions {
        renderer: eframe::Renderer::Wgpu,
        viewport: egui::ViewportBuilder::default().with_inner_size([800.0, 600.0]),
        ..Default::default()
    };
    eframe::run_native(
        TITLE,
        options,
        Box::new(|cc| {
            let state = cc
                .wgpu_render_state
                .as_ref()
                .ok_or_else(|| std::io::Error::other("wgpu no disponible"))?;
            println!("WGPU_ADAPTER {:?}", state.adapter.get_info());
            let triangles = box_triangles_mm(20.0, 30.0, 40.0)
                .map_err(|e| std::io::Error::other(format!("OCCT: {e:?}")))?;
            Ok(Box::new(Probe {
                triangles,
                yaw: 0.65,
                pitch: -0.45,
                selected: None,
                ready: false,
                last_layout: None,
            }))
        }),
    )
}
