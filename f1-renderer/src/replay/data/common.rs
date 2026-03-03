use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

#[derive(Deserialize, Debug, Clone)]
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

#[derive(Debug, Clone)]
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
