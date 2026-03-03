use bevy::prelude::*;

use crate::replay::rendering::trails::draw_driver_trails;
use crate::replay::state::{ActiveMode, DriverCar, QualifyingResources, RaceResources, TrailState};

pub fn update_trails(
    mut trail: ResMut<TrailState>,
    car_query: Query<(&DriverCar, &Transform, &Visibility)>,
) {
    if !trail.enabled {
        return;
    }

    for (car, transform, visibility) in &car_query {
        if *visibility == Visibility::Hidden {
            continue;
        }

        let pos = transform.translation;
        let last = trail.last_points.get(&car.code).copied();

        if let Some(prev) = last {
            if prev.distance_squared(pos) < trail.min_distance * trail.min_distance {
                continue;
            }
        }

        trail.points.entry(car.code.clone()).or_default().push(pos);
        trail.last_points.insert(car.code.clone(), pos);

        let max_points = trail.max_points;
        if let Some(points) = trail.points.get_mut(&car.code) {
            if points.len() > max_points {
                let drain = points.len() - max_points;
                points.drain(0..drain);
            }
        }
    }
}

pub fn draw_trails(
    mut gizmos: Gizmos,
    trail: Res<TrailState>,
    mode: Res<ActiveMode>,
    race: Option<Res<RaceResources>>,
    qualifying: Option<Res<QualifyingResources>>,
) {
    if !trail.enabled {
        return;
    }

    for (code, points) in &trail.points {
        let color = match *mode {
            ActiveMode::Race => race
                .as_ref()
                .and_then(|r| r.data.driver_colors.get(code).copied())
                .map(|(r, g, b)| Color::srgb_u8(r, g, b).with_alpha(0.7))
                .unwrap_or(Color::WHITE.with_alpha(0.7)),
            ActiveMode::Qualifying => qualifying
                .as_ref()
                .and_then(|q| {
                    q.data
                        .results
                        .iter()
                        .find(|res| res.code == *code)
                        .map(|res| res.color)
                })
                .map(|(r, g, b)| Color::srgb_u8(r, g, b).with_alpha(0.7))
                .unwrap_or_else(|| {
                    if qualifying
                        .as_ref()
                        .and_then(|q| q.comparison_driver.as_ref())
                        .map(|c| c == code)
                        .unwrap_or(false)
                    {
                        Color::srgb(1.0, 0.9, 0.2).with_alpha(0.85)
                    } else {
                        Color::WHITE.with_alpha(0.7)
                    }
                }),
        };

        draw_driver_trails(&mut gizmos, points, color);
    }
}
