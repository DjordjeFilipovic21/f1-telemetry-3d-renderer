use serde::Deserialize;
use std::collections::HashMap;

use crate::replay::data::common::{TrackStatus, WeatherData};

#[derive(Deserialize, Debug, Clone)]
pub struct RaceReplayData {
    pub frames: Vec<RaceFrame>,
    pub driver_colors: HashMap<String, (u8, u8, u8)>,
    pub track_statuses: Vec<TrackStatus>,
    pub total_laps: u32,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RaceFrame {
    pub t: f32,
    pub lap: u32,
    pub drivers: HashMap<String, RaceDriverData>,
    pub weather: Option<WeatherData>,
}

#[derive(Deserialize, Debug, Clone)]
pub struct RaceDriverData {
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
