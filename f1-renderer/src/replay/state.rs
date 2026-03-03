use bevy::prelude::*;
use std::collections::HashMap;

use crate::replay::data::qualifying::{
    DrsZone, QualifyingFrame, QualifyingReplayData, QualifyingSegment,
};
use crate::replay::data::race::RaceReplayData;
use crate::replay::geometry::apex::ApexMarker;

#[derive(Resource)]
pub struct RaceResources {
    pub data: RaceReplayData,
    pub max_time: f32,
}

#[derive(Resource)]
pub struct QualifyingResources {
    pub data: QualifyingReplayData,
    pub selected_driver: Option<String>,
    pub selected_segment: QualifyingSegment,
    pub loaded_frames: Vec<QualifyingFrame>,
    pub comparison_driver: Option<String>,
    pub comparison_frames: Vec<QualifyingFrame>,
    pub drs_zones: Vec<DrsZone>,
    pub compare_enabled: bool,
    pub lap_max_time: f32,
    pub lap_distance_max: f32,
}

impl QualifyingResources {
    pub fn new(data: QualifyingReplayData) -> Self {
        Self {
            data,
            selected_driver: None,
            selected_segment: QualifyingSegment::Q3,
            loaded_frames: Vec::new(),
            comparison_driver: None,
            comparison_frames: Vec::new(),
            drs_zones: Vec::new(),
            compare_enabled: true,
            lap_max_time: 0.0,
            lap_distance_max: 0.0,
        }
    }
}

#[derive(Resource)]
pub struct PlaybackState {
    pub current_time: f32,
    pub speed: f32,
    pub paused: bool,
    pub max_time: f32,
}

#[derive(Resource)]
pub struct CameraState {
    pub target_driver: Option<String>,
    pub offset: Vec3,
    pub mode: CameraMode,
    pub pov_forward: Vec3,
    pub zoom: f32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CameraMode {
    OverheadFollow,
    DriverPov,
    Birdseye,
}

#[derive(Component)]
pub struct DriverCar {
    pub code: String,
    pub y_offset: f32,
}

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
pub enum CarRole {
    Race,
    QualifyingPrimary,
    QualifyingComparison,
}

#[derive(Resource)]
pub struct TrailState {
    pub enabled: bool,
    pub points: HashMap<String, Vec<Vec3>>,
    pub last_points: HashMap<String, Vec3>,
    pub max_points: usize,
    pub min_distance: f32,
}

impl TrailState {
    pub fn new(max_points: usize, min_distance: f32) -> Self {
        Self {
            enabled: true,
            points: HashMap::new(),
            last_points: HashMap::new(),
            max_points,
            min_distance,
        }
    }
}

#[derive(Resource, Default, Clone)]
pub struct TrackGeometry {
    pub center: Vec<Vec3>,
    pub half_widths: Vec<f32>,
    pub inner: Vec<Vec3>,
    pub outer: Vec<Vec3>,
    pub apexes: Vec<ApexMarker>,
    pub bounds_min: Vec3,
    pub bounds_max: Vec3,
    pub view_center: Vec3,
    pub view_radius: f32,
}

#[derive(Resource, Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActiveMode {
    Race,
    Qualifying,
}

#[derive(Resource, Default)]
pub struct QualifyingUiState {
    pub show_segment_selector: bool,
}
