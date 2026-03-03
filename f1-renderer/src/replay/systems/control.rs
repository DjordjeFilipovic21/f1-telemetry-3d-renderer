use bevy::input::mouse::MouseWheel;
use bevy::prelude::*;

use crate::replay::constants::{SPEED_MAX, SPEED_MIN};
use crate::replay::state::{CameraState, PlaybackState};
use crate::replay::systems::camera::next_camera_mode;

pub fn control_system(
    mut playback: ResMut<PlaybackState>,
    time: Res<Time>,
    keyboard: Res<ButtonInput<KeyCode>>,
    mut camera_state: ResMut<CameraState>,
    mut mouse_wheel: EventReader<MouseWheel>,
) {
    if keyboard.just_pressed(KeyCode::Space) {
        playback.paused = !playback.paused;
    }

    if keyboard.just_pressed(KeyCode::ArrowUp) {
        playback.speed = (playback.speed * 2.0).min(SPEED_MAX);
    }
    if keyboard.just_pressed(KeyCode::ArrowDown) {
        playback.speed = (playback.speed / 2.0).max(SPEED_MIN);
    }

    if keyboard.just_pressed(KeyCode::Digit1) {
        playback.speed = 0.5;
    }
    if keyboard.just_pressed(KeyCode::Digit2) {
        playback.speed = 1.0;
    }
    if keyboard.just_pressed(KeyCode::Digit3) {
        playback.speed = 2.0;
    }
    if keyboard.just_pressed(KeyCode::Digit4) {
        playback.speed = 4.0;
    }

    if keyboard.pressed(KeyCode::ArrowRight) {
        playback.current_time += 5.0 * playback.speed * time.delta_secs();
        playback.paused = true;
    }
    if keyboard.pressed(KeyCode::ArrowLeft) {
        playback.current_time -= 5.0 * playback.speed * time.delta_secs();
        playback.paused = true;
    }

    if keyboard.just_pressed(KeyCode::KeyR) {
        playback.current_time = 0.0;
        playback.paused = true;
    }

    if keyboard.just_pressed(KeyCode::KeyC) {
        camera_state.mode = next_camera_mode(camera_state.mode);
        println!("Camera Mode: {:?}", camera_state.mode);
    }

    for event in mouse_wheel.read() {
        camera_state.zoom *= 1.0 - (event.y * 0.1);
        camera_state.zoom = camera_state.zoom.clamp(0.3, 3.0);
    }

    if !playback.paused {
        playback.current_time += time.delta_secs() * playback.speed;
    }

    playback.current_time = playback.current_time.clamp(0.0, playback.max_time.max(0.0));
}
