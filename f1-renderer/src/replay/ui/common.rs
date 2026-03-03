use bevy_egui::egui;

use crate::replay::state::PlaybackState;

pub fn draw_playback_controls(ui: &mut egui::Ui, playback: &mut PlaybackState) {
    ui.horizontal(|ui| {
        if ui
            .button(if playback.paused { "Play" } else { "Pause" })
            .clicked()
        {
            playback.paused = !playback.paused;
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
            if (playback.speed - speed).abs() < f32::EPSILON {
                text = text.strong();
            }
            if ui.button(text).clicked() {
                playback.speed = speed;
            }
        }

        ui.separator();
    });

    let slider =
        egui::Slider::new(&mut playback.current_time, 0.0..=playback.max_time).text("Time");
    let response = ui.add(slider);
    if response.changed() {
        playback.paused = true;
    }
}

pub fn driver_label_offset(code: &str) -> bevy::prelude::Vec2 {
    let mut hash: u32 = 0;
    for b in code.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as u32);
    }
    let side = if hash % 2 == 0 { -1.0 } else { 1.0 };
    let vertical = -30.0 - (hash % 5) as f32 * 4.0;
    bevy::prelude::Vec2::new(40.0 * side, vertical)
}
