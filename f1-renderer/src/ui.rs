use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::{CameraState, DriverCar, RaceData, RaceTime};

pub fn ui_system(
    mut contexts: EguiContexts,
    mut race_time: ResMut<RaceTime>,
    race_data: Res<RaceData>,
    mut camera_state: ResMut<CameraState>,
    car_query: Query<(&DriverCar, &GlobalTransform)>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    let frames = &race_data.telemetry.frames;
    if frames.is_empty() {
        return;
    }

    let mut frame_idx = frames.partition_point(|f| f.t < race_time.current_time);
    if frame_idx >= frames.len() {
        frame_idx = frames.len() - 1;
    }
    let frame = &frames[frame_idx];

    egui::SidePanel::left("leaderboard_panel")
        .resizable(false)
        .default_width(220.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Leaderboard");
            ui.separator();

            let mut drivers: Vec<_> = frame.drivers.iter().collect();
            drivers.sort_by_key(|(_, data)| data.position);

            for (code, data) in drivers {
                let color = race_data
                    .telemetry
                    .driver_colors
                    .get(code)
                    .map(|(r, g, b)| egui::Color32::from_rgb(*r, *g, *b))
                    .unwrap_or(egui::Color32::WHITE);

                let label = format!("{:>2}. {}", data.position, code);
                let is_selected = camera_state.target_driver.as_deref() == Some(code.as_str());
                let response =
                    ui.selectable_label(is_selected, egui::RichText::new(label).color(color));
                if response.clicked() {
                    camera_state.target_driver = Some(code.clone());
                }
            }
        });

    egui::TopBottomPanel::bottom("playback_panel")
        .resizable(false)
        .default_height(80.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.horizontal(|ui| {
                if ui
                    .button(if race_time.paused { "Play" } else { "Pause" })
                    .clicked()
                {
                    race_time.paused = !race_time.paused;
                }

                ui.separator();

                for (label, speed) in [
                    ("0.25x", 0.25),
                    ("0.5x", 0.5),
                    ("1x", 1.0),
                    ("2x", 2.0),
                    ("4x", 4.0),
                ] {
                    let mut text = egui::RichText::new(label);
                    if (race_time.speed - speed).abs() < f32::EPSILON {
                        text = text.strong();
                    }
                    if ui.button(text).clicked() {
                        race_time.speed = speed;
                    }
                }

                ui.separator();
            });

            let slider = egui::Slider::new(&mut race_time.current_time, 0.0..=race_data.max_time)
                .text("Time");
            let response = ui.add(slider);
            if response.changed() {
                race_time.paused = true;
            }
        });

    egui::SidePanel::right("telemetry_panel")
        .resizable(false)
        .default_width(240.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Telemetry");
            ui.separator();

            let Some(target_code) = camera_state.target_driver.as_ref() else {
                ui.label("No driver selected");
                return;
            };

            let Some(driver_data) = frame.drivers.get(target_code) else {
                ui.label("Driver data unavailable");
                return;
            };

            ui.label(format!("Driver: {}", target_code));
            ui.label(format!("Speed: {:.1} km/h", driver_data.speed));
            ui.label(format!("Gear: {}", driver_data.gear));
            ui.label("RPM: N/A");

            let throttle = (driver_data.throttle / 100.0).clamp(0.0, 1.0);
            ui.add(
                egui::ProgressBar::new(throttle)
                    .fill(egui::Color32::GREEN)
                    .text(format!("Throttle {:.0}%", throttle * 100.0)),
            );

            let brake = (driver_data.brake / 100.0).clamp(0.0, 1.0);
            ui.add(
                egui::ProgressBar::new(brake)
                    .fill(egui::Color32::RED)
                    .text(format!("Brake {:.0}%", brake * 100.0)),
            );
        });

    // Driver labels + connector lines (screen-space overlay)
    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

    // Get the rect that is NOT covered by any panel – labels outside this are inside a panel.
    let available = contexts.ctx_mut().available_rect();

    let layer_id = egui::LayerId::new(egui::Order::Foreground, egui::Id::new("driver_labels"));
    let painter = contexts.ctx_mut().layer_painter(layer_id);

    for (car, transform) in &car_query {
        let world_pos = transform.translation();
        let Ok(screen_pos) = camera.world_to_viewport(camera_transform, world_pos) else {
            continue;
        };

        let offset = driver_label_offset(&car.code);
        let label_pos = screen_pos + offset;

        // Skip labels that would overlap UI panels
        if !available.contains(egui::pos2(label_pos.x, label_pos.y)) {
            continue;
        }

        let color = race_data
            .telemetry
            .driver_colors
            .get(&car.code)
            .map(|(r, g, b)| egui::Color32::from_rgb(*r, *g, *b))
            .unwrap_or(egui::Color32::WHITE);

        painter.line_segment(
            [
                egui::pos2(screen_pos.x, screen_pos.y),
                egui::pos2(label_pos.x, label_pos.y),
            ],
            egui::Stroke::new(1.0, color),
        );
        painter.text(
            egui::pos2(label_pos.x, label_pos.y),
            egui::Align2::CENTER_CENTER,
            car.code.as_str(),
            egui::FontId::proportional(12.0),
            color,
        );
    }
}

fn driver_label_offset(code: &str) -> Vec2 {
    let mut hash: u32 = 0;
    for b in code.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as u32);
    }
    let side = if hash % 2 == 0 { -1.0 } else { 1.0 };
    let vertical = -30.0 - (hash % 5) as f32 * 4.0;
    Vec2::new(40.0 * side, vertical)
}
