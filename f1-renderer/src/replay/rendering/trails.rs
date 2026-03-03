use bevy::prelude::*;

pub fn draw_driver_trails(gizmos: &mut Gizmos, points: &[Vec3], color: Color) {
    if points.len() < 2 {
        return;
    }
    for segment in points.windows(2) {
        gizmos.line(segment[0], segment[1], color);
    }
}
