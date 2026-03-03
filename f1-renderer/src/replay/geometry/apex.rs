use bevy::prelude::*;

use crate::replay::constants::{TRACK_APEX_ANGLE_THRESHOLD_DEG, TRACK_APEX_MIN_INDEX_GAP};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ApexSide {
    Inner,
    Outer,
}

#[derive(Clone, Copy, Debug)]
pub struct ApexMarker {
    pub index: usize,
    pub side: ApexSide,
    pub angle_deg: f32,
}

pub fn detect_apex_markers(center: &[Vec3], inner: &[Vec3], outer: &[Vec3]) -> Vec<ApexMarker> {
    let n = center.len();
    if n < 3 || inner.len() != n || outer.len() != n {
        return Vec::new();
    }

    let angle_threshold = TRACK_APEX_ANGLE_THRESHOLD_DEG.to_radians();
    let mut candidates: Vec<(usize, f32, f32)> = Vec::new();
    for i in 0..n {
        let p_prev = center[(i + n - 1) % n];
        let p_curr = center[i];
        let p_next = center[(i + 1) % n];

        let v_prev = Vec2::new(p_curr.x - p_prev.x, p_curr.z - p_prev.z).normalize_or_zero();
        let v_next = Vec2::new(p_next.x - p_curr.x, p_next.z - p_curr.z).normalize_or_zero();
        if v_prev.length_squared() < 1e-6 || v_next.length_squared() < 1e-6 {
            continue;
        }

        let dot = v_prev.dot(v_next).clamp(-1.0, 1.0);
        let angle = dot.acos();
        if angle < angle_threshold {
            continue;
        }
        let cross = v_prev.x * v_next.y - v_prev.y * v_next.x;
        candidates.push((i, angle, cross));
    }

    if candidates.is_empty() {
        return Vec::new();
    }

    candidates.sort_by(|a, b| b.1.total_cmp(&a.1));
    let mut chosen: Vec<(usize, f32, f32)> = Vec::new();
    for candidate in candidates {
        let too_close = chosen.iter().any(|existing| {
            cyclic_index_distance(candidate.0, existing.0, n) < TRACK_APEX_MIN_INDEX_GAP
        });
        if !too_close {
            chosen.push(candidate);
        }
    }

    chosen.sort_by(|a, b| a.0.cmp(&b.0));
    chosen
        .into_iter()
        .map(|(idx, angle, cross)| {
            let p_prev = center[(idx + n - 1) % n];
            let p_next = center[(idx + 1) % n];
            let tangent = Vec2::new(p_next.x - p_prev.x, p_next.z - p_prev.z).normalize_or_zero();
            let left = Vec2::new(-tangent.y, tangent.x);
            let desired = if cross >= 0.0 { left } else { -left };

            let to_inner = Vec2::new(inner[idx].x - center[idx].x, inner[idx].z - center[idx].z);
            let to_outer = Vec2::new(outer[idx].x - center[idx].x, outer[idx].z - center[idx].z);

            let side = if to_inner.dot(desired) >= to_outer.dot(desired) {
                ApexSide::Inner
            } else {
                ApexSide::Outer
            };

            ApexMarker {
                index: idx,
                side,
                angle_deg: angle.to_degrees(),
            }
        })
        .collect()
}

fn cyclic_index_distance(a: usize, b: usize, len: usize) -> usize {
    let d = a.abs_diff(b);
    d.min(len - d)
}
