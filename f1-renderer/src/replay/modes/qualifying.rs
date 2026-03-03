use bevy::prelude::*;

use crate::replay::constants::{TRAIL_MAX_POINTS, TRAIL_MIN_DISTANCE};
use crate::replay::data::{QualifyingFrame, QualifyingReplayData, QualifyingSegment};
use crate::replay::geometry::track::build_track_geometry_for_qualifying;
use crate::replay::state::{
    ActiveMode, CameraMode, CameraState, PlaybackState, QualifyingResources, QualifyingUiState,
    TrailState,
};
use crate::replay::systems::animation::animate_qualifying_cars;
use crate::replay::systems::camera::camera_follow_system;
use crate::replay::systems::control::control_system;
use crate::replay::systems::setup::setup_scene;
use crate::replay::systems::track_visualization::track_visualization;
use crate::replay::systems::trails::{draw_trails, update_trails};
use crate::replay::ui::qualifying::{init_qualifying_selection, qualifying_ui_system};

pub fn configure(app: &mut App, data: QualifyingReplayData, track_slug: Option<&str>) {
    let reference_frames = pick_reference_frames(&data);
    let track_geometry = build_track_geometry_for_qualifying(&reference_frames, track_slug);

    let mut qualifying = QualifyingResources::new(data);

    let mut playback = PlaybackState {
        current_time: 0.0,
        speed: 1.0,
        paused: false,
        max_time: 0.0,
    };
    let mut camera_state = CameraState {
        target_driver: None,
        offset: Vec3::new(0.0, 50.0, 30.0),
        mode: CameraMode::OverheadFollow,
        pov_forward: Vec3::Z,
        zoom: 1.0,
    };

    init_qualifying_selection(&mut qualifying, &mut playback, &mut camera_state);

    app.insert_resource(ActiveMode::Qualifying)
        .insert_resource(track_geometry)
        .insert_resource(qualifying)
        .insert_resource(playback)
        .insert_resource(camera_state)
        .insert_resource(QualifyingUiState::default())
        .insert_resource(TrailState::new(TRAIL_MAX_POINTS, TRAIL_MIN_DISTANCE))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            (
                control_system,
                animate_qualifying_cars.after(control_system),
                update_trails.after(animate_qualifying_cars),
                camera_follow_system.after(animate_qualifying_cars),
                track_visualization,
                draw_trails.after(update_trails),
                qualifying_ui_system,
                sync_playback_limit,
            ),
        );
}

fn pick_reference_frames(data: &QualifyingReplayData) -> Vec<QualifyingFrame> {
    let mut results = data.results.clone();
    results.sort_by_key(|r| r.position);

    for result in results {
        if let Some(driver) = data.telemetry.get(&result.code) {
            if let Some(seg) = driver
                .segment(QualifyingSegment::Q3)
                .filter(|s| !s.frames.is_empty())
            {
                return seg.frames.clone();
            }
            if let Some(seg) = driver
                .segment(QualifyingSegment::Q2)
                .filter(|s| !s.frames.is_empty())
            {
                return seg.frames.clone();
            }
            if let Some(seg) = driver
                .segment(QualifyingSegment::Q1)
                .filter(|s| !s.frames.is_empty())
            {
                return seg.frames.clone();
            }
        }
    }

    Vec::new()
}

fn sync_playback_limit(
    qualifying: Option<Res<QualifyingResources>>,
    mut playback: ResMut<PlaybackState>,
) {
    if let Some(quali) = qualifying {
        playback.max_time = quali.lap_max_time;
    }
}
