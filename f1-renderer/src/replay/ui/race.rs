use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::replay::state::{CameraState, DriverCar, PlaybackState, RaceResources};
use crate::replay::ui::common::{draw_playback_controls, driver_label_offset};

pub fn race_ui_system(
    mut contexts: EguiContexts,
    mut playback: ResMut<PlaybackState>,
    race: Option<Res<RaceResources>>,
    mut camera_state: ResMut<CameraState>,
    car_query: Query<(&DriverCar, &GlobalTransform)>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    let Some(race) = race else {
        return;
    };
    if race.data.frames.is_empty() {
        return;
    }

    let frames = &race.data.frames;
    let mut frame_idx = frames.partition_point(|f| f.t < playback.current_time);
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
                let color = race
                    .data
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
            draw_playback_controls(ui, &mut playback);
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

    let Ok((camera, camera_transform)) = camera_query.get_single() else {
        return;
    };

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

        if !available.contains(egui::pos2(label_pos.x, label_pos.y)) {
            continue;
        }

        let color = race
            .data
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
