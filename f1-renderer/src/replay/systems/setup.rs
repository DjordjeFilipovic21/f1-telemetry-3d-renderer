use bevy::prelude::*;

use crate::replay::rendering::cars::{spawn_qualifying_cars, spawn_race_cars};
use crate::replay::rendering::track::spawn_track;
use crate::replay::state::{ActiveMode, QualifyingResources, RaceResources, TrackGeometry};

pub fn setup_scene(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mode: Res<ActiveMode>,
    track_geometry: Res<TrackGeometry>,
    race: Option<Res<RaceResources>>,
    qualifying: Option<Res<QualifyingResources>>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, 100.0, 100.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.spawn((
        DirectionalLight {
            illuminance: 10000.0,
            shadows_enabled: true,
            ..default()
        },
        Transform::from_xyz(100.0, 200.0, 100.0).looking_at(Vec3::ZERO, Vec3::Y),
    ));

    commands.insert_resource(AmbientLight {
        color: Color::WHITE,
        brightness: 500.0,
        ..default()
    });

    spawn_track(&mut commands, &track_geometry, &mut meshes, &mut materials);

    if !track_geometry.apexes.is_empty() {
        let max_apex = track_geometry
            .apexes
            .iter()
            .map(|a| a.angle_deg)
            .fold(0.0f32, f32::max);
        println!(
            "Apex detection: {} apex points, sharpest angle {:.1}deg",
            track_geometry.apexes.len(),
            max_apex
        );
    }

    match *mode {
        ActiveMode::Race => {
            if let Some(race) = race {
                spawn_race_cars(&mut commands, &asset_server, &race);
            }
        }
        ActiveMode::Qualifying => {
            if let Some(quali) = qualifying {
                spawn_qualifying_cars(&mut commands, &asset_server, &quali);
            }
        }
    }
}
