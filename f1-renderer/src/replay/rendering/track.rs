use bevy::prelude::*;

use crate::replay::constants::TRACK_SURFACE_Y_OFFSET;
use crate::replay::geometry::mesh::{build_track_surface_mesh, spawn_apex_kerbs};
use crate::replay::state::TrackGeometry;

pub fn spawn_track(
    commands: &mut Commands,
    track_geometry: &TrackGeometry,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if let Some(track_mesh) = build_track_surface_mesh(track_geometry) {
        let mesh_handle = meshes.add(track_mesh);
        let material_handle = materials.add(StandardMaterial {
            base_color: Color::srgb(0.14, 0.14, 0.14),
            perceptual_roughness: 0.95,
            metallic: 0.0,
            ..default()
        });

        commands.spawn((
            Mesh3d(mesh_handle),
            MeshMaterial3d(material_handle),
            Transform::from_xyz(0.0, TRACK_SURFACE_Y_OFFSET, 0.0),
        ));
    }

    spawn_apex_kerbs(commands, track_geometry, meshes, materials);
}
