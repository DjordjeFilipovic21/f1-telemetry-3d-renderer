use bevy::prelude::*;

use crate::replay::constants::{TRACK_APEX_ANGLE_THRESHOLD_DEG, TRACK_APEX_MARKER_HEIGHT};
use crate::replay::geometry::apex::ApexSide;
use crate::replay::geometry::track::{map_track_pos, open_loop_vec3};
use crate::replay::state::{ActiveMode, QualifyingResources, TrackGeometry};

pub fn track_visualization(
    mut gizmos: Gizmos,
    track_geometry: Res<TrackGeometry>,
    mode: Res<ActiveMode>,
    qualifying: Option<Res<QualifyingResources>>,
) {
    for line in [&track_geometry.inner, &track_geometry.outer] {
        if line.len() < 2 {
            continue;
        }
        for segment in line.windows(2) {
            gizmos.line(segment[0], segment[1], Color::WHITE);
        }
    }

    let center = open_loop_vec3(&track_geometry.center);
    let inner = open_loop_vec3(&track_geometry.inner);
    let outer = open_loop_vec3(&track_geometry.outer);
    if center.len() >= 3 && inner.len() == center.len() && outer.len() == center.len() {
        for apex in &track_geometry.apexes {
            if apex.index >= center.len() {
                continue;
            }
            let apex_center = center[apex.index];
            let apex_side = match apex.side {
                ApexSide::Inner => inner[apex.index],
                ApexSide::Outer => outer[apex.index],
            };
            let marker_height = TRACK_APEX_MARKER_HEIGHT
                + (apex.angle_deg - TRACK_APEX_ANGLE_THRESHOLD_DEG).max(0.0) * 0.08;
            let marker_top = apex_side + Vec3::Y * marker_height;

            gizmos.line(apex_center, apex_side, Color::srgb(1.0, 0.2, 0.2));
            gizmos.line(apex_side, marker_top, Color::srgb(1.0, 0.0, 0.0));
        }
    }

    if *mode == ActiveMode::Qualifying {
        if let Some(quali) = qualifying {
            draw_drs_zone_markers(&mut gizmos, &quali);
        }
    }
}

fn draw_drs_zone_markers(gizmos: &mut Gizmos, qualifying: &QualifyingResources) {
    if qualifying.loaded_frames.is_empty() || qualifying.drs_zones.is_empty() {
        return;
    }

    for zone in &qualifying.drs_zones {
        if let Some(start_frame) = closest_frame_by_dist(&qualifying.loaded_frames, zone.zone_start)
        {
            let p = map_track_pos(start_frame.telemetry.x, start_frame.telemetry.y);
            gizmos.line(p, p + Vec3::Y * 6.0, Color::srgb(0.2, 1.0, 0.2));
        }
        if let Some(end_dist) = zone.zone_end {
            if let Some(end_frame) = closest_frame_by_dist(&qualifying.loaded_frames, end_dist) {
                let p = map_track_pos(end_frame.telemetry.x, end_frame.telemetry.y);
                gizmos.line(p, p + Vec3::Y * 4.0, Color::srgb(0.7, 1.0, 0.7));
            }
        }
    }
}

fn closest_frame_by_dist<'a>(
    frames: &'a [crate::replay::data::QualifyingFrame],
    dist: f32,
) -> Option<&'a crate::replay::data::QualifyingFrame> {
    frames.iter().min_by(|a, b| {
        let da = (a.telemetry.dist - dist).abs();
        let db = (b.telemetry.dist - dist).abs();
        da.total_cmp(&db)
    })
}
