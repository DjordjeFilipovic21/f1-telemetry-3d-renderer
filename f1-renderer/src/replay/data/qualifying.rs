use serde::Deserialize;
use std::collections::HashMap;

use crate::replay::data::common::{TrackStatus, WeatherData};

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingReplayData {
    pub results: Vec<QualifyingResult>,
    pub telemetry: HashMap<String, QualifyingDriverTelemetry>,
    #[serde(default)]
    pub max_speed: f32,
    #[serde(default)]
    pub min_speed: f32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingResult {
    pub code: String,
    pub full_name: Option<String>,
    pub position: i32,
    pub color: (u8, u8, u8),
    #[serde(rename = "Q1")]
    pub q1: Option<String>,
    #[serde(rename = "Q2")]
    pub q2: Option<String>,
    #[serde(rename = "Q3")]
    pub q3: Option<String>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingDriverTelemetry {
    pub full_name: Option<String>,
    #[serde(rename = "Q1")]
    pub q1: Option<QualifyingSegmentData>,
    #[serde(rename = "Q2")]
    pub q2: Option<QualifyingSegmentData>,
    #[serde(rename = "Q3")]
    pub q3: Option<QualifyingSegmentData>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingSegmentData {
    pub frames: Vec<QualifyingFrame>,
    #[serde(default)]
    pub track_statuses: Vec<TrackStatus>,
    #[serde(default)]
    pub drs_zones: Vec<DrsZone>,
    #[serde(default)]
    pub max_speed: f32,
    #[serde(default)]
    pub min_speed: f32,
    pub sector_times: Option<SectorTimes>,
    pub compound: Option<i32>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingFrame {
    pub t: f32,
    pub telemetry: QualifyingTelemetryPoint,
    pub weather: Option<WeatherData>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct QualifyingTelemetryPoint {
    pub x: f32,
    pub y: f32,
    pub dist: f32,
    pub rel_dist: f32,
    pub speed: f32,
    pub gear: i32,
    pub throttle: f32,
    pub brake: f32,
    pub drs: i32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct SectorTimes {
    pub sector1: Option<f32>,
    pub sector2: Option<f32>,
    pub sector3: Option<f32>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct DrsZone {
    pub zone_start: f32,
    pub zone_end: Option<f32>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum QualifyingSegment {
    Q1,
    Q2,
    Q3,
}

impl QualifyingSegment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Q1 => "Q1",
            Self::Q2 => "Q2",
            Self::Q3 => "Q3",
        }
    }

    pub fn all() -> [Self; 3] {
        [Self::Q1, Self::Q2, Self::Q3]
    }
}

impl QualifyingDriverTelemetry {
    pub fn segment(&self, segment: QualifyingSegment) -> Option<&QualifyingSegmentData> {
        match segment {
            QualifyingSegment::Q1 => self.q1.as_ref(),
            QualifyingSegment::Q2 => self.q2.as_ref(),
            QualifyingSegment::Q3 => self.q3.as_ref(),
        }
    }
}
