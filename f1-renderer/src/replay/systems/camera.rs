use bevy::prelude::*;

use crate::replay::constants::{POV_DIR_LERP, POV_FORWARD_OFFSET, POV_HEIGHT, POV_LOOK_AHEAD};
use crate::replay::state::{CameraMode, CameraState, DriverCar, TrackGeometry};

pub fn camera_follow_system(
    mut camera_state: ResMut<CameraState>,
    mut camera_query: Query<&mut Transform, With<Camera3d>>,
    car_query: Query<(&DriverCar, &Transform), Without<Camera3d>>,
    track_geometry: Res<TrackGeometry>,
) {
    let Ok(mut cam_transform) = camera_query.get_single_mut() else {
        return;
    };

    match camera_state.mode {
        CameraMode::Birdseye => {
            if track_geometry.view_radius <= 0.0 {
                return;
            }
            let height = (track_geometry.view_radius * 2.0).max(600.0) * camera_state.zoom;
            let desired_pos = track_geometry.view_center + Vec3::new(0.0, height, 0.0);
            cam_transform.translation = cam_transform.translation.lerp(desired_pos, 0.05);
            cam_transform.look_at(track_geometry.view_center, Vec3::Y);
        }
        CameraMode::OverheadFollow | CameraMode::DriverPov => {
            if let Some(target_code) = &camera_state.target_driver {
                for (car, car_transform) in &car_query {
                    if &car.code != target_code {
                        continue;
                    }

                    let target_pos = car_transform.translation;

                    match camera_state.mode {
                        CameraMode::OverheadFollow => {
                            let desired_pos = target_pos + camera_state.offset * camera_state.zoom;
                            cam_transform.translation = desired_pos;
                            cam_transform.look_at(target_pos, Vec3::Y);
                        }
                        CameraMode::DriverPov => {
                            let forward = car_transform.forward();
                            let desired_forward = forward.normalize_or_zero();
                            camera_state.pov_forward =
                                camera_state.pov_forward.lerp(desired_forward, POV_DIR_LERP);
                            let smoothed_forward = camera_state.pov_forward.normalize_or_zero();

                            let eye = target_pos
                                + Vec3::new(0.0, POV_HEIGHT, 0.0)
                                + smoothed_forward * POV_FORWARD_OFFSET;
                            let look_at = target_pos + smoothed_forward * POV_LOOK_AHEAD;
                            cam_transform.translation = eye;
                            cam_transform.look_at(look_at, Vec3::Y);
                        }
                        CameraMode::Birdseye => {}
                    }
                    break;
                }
            }
        }
    }
}

pub fn next_camera_mode(mode: CameraMode) -> CameraMode {
    match mode {
        CameraMode::OverheadFollow => CameraMode::DriverPov,
        CameraMode::DriverPov => CameraMode::Birdseye,
        CameraMode::Birdseye => CameraMode::OverheadFollow,
    }
}
