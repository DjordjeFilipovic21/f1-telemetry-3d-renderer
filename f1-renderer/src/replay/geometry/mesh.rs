use bevy::prelude::*;
use bevy::render::mesh::Indices;
use bevy::render::render_asset::RenderAssetUsages;
use bevy::render::render_resource::PrimitiveTopology;

use crate::replay::constants::{
    TRACK_APEX_KERB_WIDTH, TRACK_APEX_KERB_Y_OFFSET, TRACK_APEX_SEGMENT_RADIUS,
    TRACK_APEX_STRIPES_PER_SEGMENT,
};
use crate::replay::geometry::apex::ApexSide;
use crate::replay::geometry::track::open_loop_vec3;
use crate::replay::state::TrackGeometry;

pub fn build_track_surface_mesh(track_geometry: &TrackGeometry) -> Option<Mesh> {
    let outer = open_loop_vec3(&track_geometry.outer);
    let inner = open_loop_vec3(&track_geometry.inner);
    if outer.len() < 3 || inner.len() < 3 || outer.len() != inner.len() {
        return None;
    }

    let n = outer.len();
    let mut positions: Vec<[f32; 3]> = Vec::with_capacity(n * 2);
    let mut normals: Vec<[f32; 3]> = Vec::with_capacity(n * 2);
    let mut uvs: Vec<[f32; 2]> = Vec::with_capacity(n * 2);

    for i in 0..n {
        let t = i as f32 / n as f32;
        positions.push([outer[i].x, 0.0, outer[i].z]);
        positions.push([inner[i].x, 0.0, inner[i].z]);
        normals.push([0.0, 1.0, 0.0]);
        normals.push([0.0, 1.0, 0.0]);
        uvs.push([t, 0.0]);
        uvs.push([t, 1.0]);
    }

    let mut indices: Vec<u32> = Vec::with_capacity(n * 6);
    for i in 0..n {
        let next = (i + 1) % n;
        let outer0 = (2 * i) as u32;
        let inner0 = outer0 + 1;
        let outer1 = (2 * next) as u32;
        let inner1 = outer1 + 1;

        indices.extend_from_slice(&[outer0, outer1, inner1]);
        indices.extend_from_slice(&[outer0, inner1, inner0]);
    }

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}

pub fn spawn_apex_kerbs(
    commands: &mut Commands,
    track_geometry: &TrackGeometry,
    meshes: &mut Assets<Mesh>,
    materials: &mut Assets<StandardMaterial>,
) {
    if track_geometry.apexes.is_empty() {
        return;
    }

    let center = open_loop_vec3(&track_geometry.center);
    let inner = open_loop_vec3(&track_geometry.inner);
    let outer = open_loop_vec3(&track_geometry.outer);
    if center.len() < 3 || center.len() != inner.len() || center.len() != outer.len() {
        return;
    }

    let n = center.len();
    let mut inner_segments: Vec<bool> = vec![false; n];
    let mut outer_segments: Vec<bool> = vec![false; n];

    for apex in &track_geometry.apexes {
        for offset in -TRACK_APEX_SEGMENT_RADIUS..=TRACK_APEX_SEGMENT_RADIUS {
            let seg = ((apex.index as i32 + offset).rem_euclid(n as i32)) as usize;
            match apex.side {
                ApexSide::Inner => {
                    inner_segments[seg] = true;
                }
                ApexSide::Outer => {
                    outer_segments[seg] = true;
                }
            }
        }
    }

    let red_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.82, 0.08, 0.08),
        perceptual_roughness: 0.9,
        metallic: 0.0,
        cull_mode: None,
        ..default()
    });
    let white_material = materials.add(StandardMaterial {
        base_color: Color::srgb(0.95, 0.95, 0.95),
        perceptual_roughness: 0.9,
        metallic: 0.0,
        cull_mode: None,
        ..default()
    });

    for side in [ApexSide::Inner, ApexSide::Outer] {
        let segments = match side {
            ApexSide::Inner => &inner_segments,
            ApexSide::Outer => &outer_segments,
        };

        for seg_idx in 0..n {
            if !segments[seg_idx] {
                continue;
            }
            let next = (seg_idx + 1) % n;

            let boundary_a = match side {
                ApexSide::Inner => inner[seg_idx],
                ApexSide::Outer => outer[seg_idx],
            };
            let boundary_b = match side {
                ApexSide::Inner => inner[next],
                ApexSide::Outer => outer[next],
            };

            let a_to_center = center[seg_idx] - boundary_a;
            let b_to_center = center[next] - boundary_b;
            if a_to_center.length_squared() < 1e-6 || b_to_center.length_squared() < 1e-6 {
                continue;
            }

            let a_inner_full = boundary_a
                + a_to_center.normalize() * TRACK_APEX_KERB_WIDTH.min(a_to_center.length() * 0.9);
            let b_inner_full = boundary_b
                + b_to_center.normalize() * TRACK_APEX_KERB_WIDTH.min(b_to_center.length() * 0.9);

            for stripe in 0..TRACK_APEX_STRIPES_PER_SEGMENT {
                let t0 = stripe as f32 / TRACK_APEX_STRIPES_PER_SEGMENT as f32;
                let t1 = (stripe + 1) as f32 / TRACK_APEX_STRIPES_PER_SEGMENT as f32;

                let edge0_a = boundary_a.lerp(boundary_b, t0);
                let edge0_b = boundary_a.lerp(boundary_b, t1);
                let edge1_a = a_inner_full.lerp(b_inner_full, t0);
                let edge1_b = a_inner_full.lerp(b_inner_full, t1);

                if let Some(mesh) = build_quad_mesh(edge0_a, edge0_b, edge1_b, edge1_a) {
                    let mesh_handle = meshes.add(mesh);
                    let stripe_idx = seg_idx * TRACK_APEX_STRIPES_PER_SEGMENT + stripe;
                    let material = if stripe_idx % 2 == 0 {
                        red_material.clone()
                    } else {
                        white_material.clone()
                    };
                    commands.spawn((
                        Mesh3d(mesh_handle),
                        MeshMaterial3d(material),
                        Transform::from_xyz(0.0, TRACK_APEX_KERB_Y_OFFSET, 0.0),
                    ));
                }
            }
        }
    }
}

fn build_quad_mesh(a: Vec3, b: Vec3, c: Vec3, d: Vec3) -> Option<Mesh> {
    let ab = b - a;
    let ad = d - a;
    if ab.length_squared() < 1e-6 || ad.length_squared() < 1e-6 {
        return None;
    }

    let positions = vec![
        [a.x, 0.0, a.z],
        [b.x, 0.0, b.z],
        [c.x, 0.0, c.z],
        [d.x, 0.0, d.z],
    ];
    let normals = vec![[0.0, 1.0, 0.0]; 4];
    let uvs = vec![[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    let indices = vec![0u32, 1, 2, 0, 2, 3];

    let mut mesh = Mesh::new(
        PrimitiveTopology::TriangleList,
        RenderAssetUsages::default(),
    );
    mesh.insert_attribute(Mesh::ATTRIBUTE_POSITION, positions);
    mesh.insert_attribute(Mesh::ATTRIBUTE_NORMAL, normals);
    mesh.insert_attribute(Mesh::ATTRIBUTE_UV_0, uvs);
    mesh.insert_indices(Indices::U32(indices));
    Some(mesh)
}
