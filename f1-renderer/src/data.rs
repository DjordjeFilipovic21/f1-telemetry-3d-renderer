use anyhow::{Context, Result};
use serde::Deserialize;
use std::collections::HashMap;
use std::path::Path;

#[derive(Deserialize, Debug)]
pub struct TelemetryData {
    pub frames: Vec<Frame>,
    pub driver_colors: HashMap<String, (u8, u8, u8)>,
    pub track_statuses: Vec<TrackStatus>,
    pub total_laps: u32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct Frame {
    pub t: f32,
    pub lap: u32,
    pub drivers: HashMap<String, DriverData>,
    pub weather: Option<WeatherData>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct DriverData {
    pub x: f32,
    pub y: f32,
    pub dist: f32,
    pub lap: f32,
    pub rel_dist: f32,
    pub speed: f32,
    pub gear: i32,
    pub drs: i32,
    pub throttle: f32,
    pub brake: f32,
    pub position: i32,
}

#[derive(Deserialize, Debug)]
pub struct TrackStatus {
    pub status: String,
    pub start_time: f32,
    pub end_time: Option<f32>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct WeatherData {
    pub track_temp: Option<f32>,
    pub air_temp: Option<f32>,
    pub humidity: Option<f32>,
    pub rain_state: String,
}

// Track layout from GeoJSON
#[derive(Debug)]
pub struct TrackLayout {
    pub name: String,
    pub centerline: Vec<(f32, f32)>,
    pub length_meters: Option<u32>,
}

#[derive(Deserialize)]
struct GeoJsonRoot {
    features: Vec<GeoJsonFeature>,
}

#[derive(Deserialize)]
struct GeoJsonFeature {
    properties: GeoJsonProperties,
    geometry: GeoJsonGeometry,
}

#[derive(Deserialize)]
struct GeoJsonProperties {
    #[serde(rename = "Name")]
    name: Option<String>,
    length: Option<u32>,
}

#[derive(Deserialize)]
struct GeoJsonGeometry {
    coordinates: Vec<[f64; 2]>,
}

impl TrackLayout {
    pub fn load_from_file(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to open track file: {}", path.display()))?;
        // Some generated files may include UTF-8 BOM. Strip it for robust parsing.
        let json = raw.trim_start_matches('\u{feff}');
        let root: GeoJsonRoot = serde_json::from_str(json).context("Failed to parse GeoJSON")?;

        let feature = root
            .features
            .into_iter()
            .next()
            .context("No features in GeoJSON")?;

        let centerline: Vec<(f32, f32)> = feature
            .geometry
            .coordinates
            .into_iter()
            .map(|coord| (coord[0] as f32, coord[1] as f32))
            .collect();

        Ok(Self {
            name: feature
                .properties
                .name
                .unwrap_or_else(|| "Unknown".to_string()),
            centerline,
            length_meters: feature.properties.length,
        })
    }
}
