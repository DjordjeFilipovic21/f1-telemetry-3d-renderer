use bevy::prelude::*;

use crate::replay::geometry::track::map_track_pos;
use crate::replay::state::{CarRole, DriverCar, PlaybackState, QualifyingResources, RaceResources};

pub fn animate_race_cars(
    playback: Res<PlaybackState>,
    race: Option<Res<RaceResources>>,
    mut query: Query<(&DriverCar, &CarRole, &mut Transform, &mut Visibility)>,
) {
    let Some(race) = race else {
        return;
    };

    let t = playback.current_time;
    let frames = &race.data.frames;
    let idx = frames.partition_point(|f| f.t < t);
    if idx == 0 || idx >= frames.len() {
        return;
    }

    let frame_b = &frames[idx];
    let frame_a = &frames[idx - 1];

    let duration = frame_b.t - frame_a.t;
    let alpha = if duration > 0.0 {
        (t - frame_a.t) / duration
    } else {
        0.0
    };

    for (car, role, mut transform, mut visibility) in &mut query {
        if *role != CarRole::Race {
            continue;
        }
        if let (Some(data_a), Some(data_b)) = (
            frame_a.drivers.get(&car.code),
            frame_b.drivers.get(&car.code),
        ) {
            let pos_a = map_track_pos(data_a.x, data_a.y);
            let pos_b = map_track_pos(data_b.x, data_b.y);
            let new_pos = pos_a.lerp(pos_b, alpha);

            let target = new_pos + Vec3::new(0.0, car.y_offset, 0.0);
            let direction = pos_b - pos_a;
            if direction.length_squared() > 0.001 {
                transform.look_at(new_pos + direction, Vec3::Y);
            }
            transform.translation = target;
            *visibility = Visibility::Visible;
        } else {
            *visibility = Visibility::Hidden;
        }
    }
}

pub fn animate_qualifying_cars(
    playback: Res<PlaybackState>,
    qualifying: Option<ResMut<QualifyingResources>>,
    mut query: Query<(&mut DriverCar, &CarRole, &mut Transform, &mut Visibility)>,
) {
    let Some(qualifying) = qualifying else {
        return;
    };

    let t = playback.current_time;

    for (mut car, role, mut transform, mut visibility) in &mut query {
        match *role {
            CarRole::QualifyingPrimary => {
                let code = qualifying
                    .selected_driver
                    .clone()
                    .unwrap_or_else(|| "DRV".to_string());
                car.code = code.clone();

                if let Some((new_pos, look_target)) =
                    interpolate_lap_transform(&qualifying.loaded_frames, t)
                {
                    transform.translation = new_pos + Vec3::new(0.0, car.y_offset, 0.0);
                    transform.look_at(look_target, Vec3::Y);
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            CarRole::QualifyingComparison => {
                if !qualifying.compare_enabled || qualifying.comparison_frames.is_empty() {
                    *visibility = Visibility::Hidden;
                    continue;
                }

                car.code = qualifying
                    .comparison_driver
                    .clone()
                    .unwrap_or_else(|| "CMP".to_string());

                if let Some((new_pos, look_target)) =
                    interpolate_lap_transform(&qualifying.comparison_frames, t)
                {
                    transform.translation = new_pos + Vec3::new(0.0, car.y_offset, 0.0);
                    transform.look_at(look_target, Vec3::Y);
                    *visibility = Visibility::Visible;
                } else {
                    *visibility = Visibility::Hidden;
                }
            }
            CarRole::Race => {}
        }
    }
}

fn interpolate_lap_transform(
    frames: &[crate::replay::data::QualifyingFrame],
    t: f32,
) -> Option<(Vec3, Vec3)> {
    if frames.len() < 2 {
        return None;
    }

    let idx = frames.partition_point(|f| f.t < t);
    if idx == 0 {
        let p = map_track_pos(frames[0].telemetry.x, frames[0].telemetry.y);
        let n = map_track_pos(frames[1].telemetry.x, frames[1].telemetry.y);
        return Some((p, n));
    }
    if idx >= frames.len() {
        let p = map_track_pos(
            frames[frames.len() - 1].telemetry.x,
            frames[frames.len() - 1].telemetry.y,
        );
        let n = map_track_pos(
            frames[frames.len() - 2].telemetry.x,
            frames[frames.len() - 2].telemetry.y,
        );
        return Some((p, p + (p - n)));
    }

    let frame_b = &frames[idx];
    let frame_a = &frames[idx - 1];
    let dt = frame_b.t - frame_a.t;
    let alpha = if dt > 0.0 { (t - frame_a.t) / dt } else { 0.0 };

    let pos_a = map_track_pos(frame_a.telemetry.x, frame_a.telemetry.y);
    let pos_b = map_track_pos(frame_b.telemetry.x, frame_b.telemetry.y);
    let pos = pos_a.lerp(pos_b, alpha);
    let direction = (pos_b - pos_a).normalize_or_zero();
    let look = if direction.length_squared() > 0.0 {
        pos + direction * 5.0
    } else {
        pos_b
    };
    Some((pos, look))
}
