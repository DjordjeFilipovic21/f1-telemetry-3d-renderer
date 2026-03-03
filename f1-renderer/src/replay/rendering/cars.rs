use bevy::prelude::*;

use crate::replay::constants::{
    CAR_SCALE, CAR_SCENE, CAR_Y_OFFSET_MAX, CAR_Y_OFFSET_MIN, MODEL_YAW_CORRECTION,
};
use crate::replay::geometry::track::map_track_pos;
use crate::replay::state::{CarRole, DriverCar, QualifyingResources, RaceResources};

pub fn spawn_race_cars(commands: &mut Commands, asset_server: &AssetServer, race: &RaceResources) {
    let car_handle: Handle<Scene> = asset_server.load(CAR_SCENE);

    if let Some(first_frame) = race.data.frames.first() {
        for (code, data) in &first_frame.drivers {
            let y_offset = driver_height_offset(code);
            commands
                .spawn((
                    Transform::from_translation(map_track_pos(data.x, data.y))
                        .with_scale(Vec3::splat(CAR_SCALE)),
                    DriverCar {
                        code: code.clone(),
                        y_offset,
                    },
                    CarRole::Race,
                    Visibility::Visible,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        SceneRoot(car_handle.clone()),
                        Transform::from_rotation(Quat::from_rotation_y(MODEL_YAW_CORRECTION)),
                    ));
                });
        }
    }
}

pub fn spawn_qualifying_cars(
    commands: &mut Commands,
    asset_server: &AssetServer,
    quali: &QualifyingResources,
) {
    let car_handle: Handle<Scene> = asset_server.load(CAR_SCENE);

    let primary_code = quali
        .selected_driver
        .clone()
        .unwrap_or_else(|| "DRV".to_string());
    let primary_pos = quali
        .loaded_frames
        .first()
        .map(|f| map_track_pos(f.telemetry.x, f.telemetry.y))
        .unwrap_or(Vec3::ZERO);

    commands
        .spawn((
            Transform::from_translation(primary_pos).with_scale(Vec3::splat(CAR_SCALE)),
            DriverCar {
                code: primary_code.clone(),
                y_offset: driver_height_offset(&primary_code),
            },
            CarRole::QualifyingPrimary,
            Visibility::Visible,
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(car_handle.clone()),
                Transform::from_rotation(Quat::from_rotation_y(MODEL_YAW_CORRECTION)),
            ));
        });

    let cmp_code = quali
        .comparison_driver
        .clone()
        .unwrap_or_else(|| "CMP".to_string());
    let cmp_pos = quali
        .comparison_frames
        .first()
        .map(|f| map_track_pos(f.telemetry.x, f.telemetry.y))
        .unwrap_or(Vec3::ZERO);

    commands
        .spawn((
            Transform::from_translation(cmp_pos).with_scale(Vec3::splat(CAR_SCALE)),
            DriverCar {
                code: cmp_code.clone(),
                y_offset: driver_height_offset(&cmp_code) + 0.02,
            },
            CarRole::QualifyingComparison,
            if quali.comparison_frames.is_empty() {
                Visibility::Hidden
            } else {
                Visibility::Visible
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                SceneRoot(car_handle.clone()),
                Transform::from_rotation(Quat::from_rotation_y(MODEL_YAW_CORRECTION)),
            ));
        });
}

pub fn driver_height_offset(code: &str) -> f32 {
    let mut hash: u32 = 0;
    for b in code.bytes() {
        hash = hash.wrapping_mul(31).wrapping_add(b as u32);
    }
    let normalized = (hash % 100) as f32 / 100.0;
    CAR_Y_OFFSET_MIN + normalized * (CAR_Y_OFFSET_MAX - CAR_Y_OFFSET_MIN)
}
