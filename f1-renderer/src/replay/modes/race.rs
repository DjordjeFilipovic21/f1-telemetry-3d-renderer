use bevy::prelude::*;

use crate::replay::constants::{TRAIL_MAX_POINTS, TRAIL_MIN_DISTANCE};
use crate::replay::data::RaceReplayData;
use crate::replay::geometry::track::build_track_geometry_for_race;
use crate::replay::state::{
    ActiveMode, CameraMode, CameraState, PlaybackState, RaceResources, TrailState,
};
use crate::replay::systems::animation::animate_race_cars;
use crate::replay::systems::camera::camera_follow_system;
use crate::replay::systems::control::control_system;
use crate::replay::systems::setup::setup_scene;
use crate::replay::systems::track_visualization::track_visualization;
use crate::replay::systems::trails::{draw_trails, update_trails};
use crate::replay::ui::race::race_ui_system;

pub fn configure(app: &mut App, data: RaceReplayData, track_slug: Option<&str>) {
    let track_geometry = build_track_geometry_for_race(&data, track_slug);
    let max_time = data.frames.last().map(|f| f.t).unwrap_or(0.0);
    let initial_target = data
        .frames
        .first()
        .and_then(|f| f.drivers.keys().next().cloned());

    app.insert_resource(ActiveMode::Race)
        .insert_resource(track_geometry)
        .insert_resource(RaceResources { data, max_time })
        .insert_resource(PlaybackState {
            current_time: 0.0,
            speed: 1.0,
            paused: false,
            max_time,
        })
        .insert_resource(CameraState {
            target_driver: initial_target,
            offset: Vec3::new(0.0, 50.0, 30.0),
            mode: CameraMode::OverheadFollow,
            pov_forward: Vec3::Z,
            zoom: 1.0,
        })
        .insert_resource(TrailState::new(TRAIL_MAX_POINTS, TRAIL_MIN_DISTANCE))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (
                control_system,
                animate_race_cars.after(control_system),
                update_trails.after(animate_race_cars),
                camera_follow_system.after(animate_race_cars),
                track_visualization,
                draw_trails.after(update_trails),
                race_ui_system,
                handle_driver_switching,
                sync_playback_limit,
            ),
        );
}

fn handle_driver_switching(
    keyboard: Res<ButtonInput<KeyCode>>,
    mut camera_state: ResMut<CameraState>,
    race: Option<Res<RaceResources>>,
) {
    if !keyboard.just_pressed(KeyCode::Tab) {
        return;
    }
    let Some(race) = race else {
        return;
    };

    let mut codes: Vec<&String> = race.data.driver_colors.keys().collect();
    if codes.is_empty() {
        return;
    }
    codes.sort();

    let current_idx = camera_state
        .target_driver
        .as_ref()
        .and_then(|t| codes.iter().position(|c| *c == t))
        .unwrap_or(0);

    let next_idx = (current_idx + 1) % codes.len();
    camera_state.target_driver = Some(codes[next_idx].to_string());
}

fn sync_playback_limit(race: Option<Res<RaceResources>>, mut playback: ResMut<PlaybackState>) {
    if let Some(race) = race {
        playback.max_time = race.max_time;
    }
}
