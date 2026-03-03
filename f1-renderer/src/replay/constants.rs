pub const TRACK_WIDTH_FALLBACK: f32 = 150.0;
pub const TRACK_SAMPLE_STRIDE: usize = 5;
pub const TRACK_ALIGN_SAMPLES: usize = 256;
pub const TRACK_WIDTH_BINS: usize = 128;
pub const TRACK_CONTAINMENT_TARGET: f32 = 0.95;
pub const TRACK_WIDTH_MARGIN: f32 = 2.5;
pub const TRACK_HALF_WIDTH_MIN: f32 = 8.0;
pub const TRACK_HALF_WIDTH_MAX: f32 = 120.0;
pub const TRACK_INFLATE_STEPS_MAX: usize = 3;
pub const TRACK_INFLATE_FACTOR: f32 = 1.07;
pub const ALIGNMENT_WIDTH_WEIGHT: f32 = 0.15;
pub const ALIGNMENT_CONTAINMENT_PENALTY: f32 = 500.0;
pub const ALIGNMENT_WARNING_THRESHOLD: f32 = 0.90;
pub const TRACK_FLIP_X: f32 = 1.0;
pub const TRACK_FLIP_Z: f32 = -1.0;
pub const TRACK_SCALE: f32 = 1.0;
pub const TRACK_SURFACE_Y_OFFSET: f32 = -0.02;
pub const TRACK_APEX_MARKER_HEIGHT: f32 = 8.0;
pub const TRACK_APEX_ANGLE_THRESHOLD_DEG: f32 = 24.0;
pub const TRACK_APEX_MIN_INDEX_GAP: usize = 8;
pub const TRACK_APEX_SEGMENT_RADIUS: i32 = 4;
pub const TRACK_APEX_KERB_WIDTH: f32 = 3.0;
pub const TRACK_APEX_KERB_Y_OFFSET: f32 = 0.015;
pub const TRACK_APEX_STRIPES_PER_SEGMENT: usize = 6;
pub const EARTH_RADIUS_M: f32 = 6_371_000.0;

pub const CAR_SCALE: f32 = 2.0;
pub const CAR_SCENE: &str = "redbull_2024.glb#Scene0";
pub const CAR_Y_OFFSET_MIN: f32 = 0.01;
pub const CAR_Y_OFFSET_MAX: f32 = 0.05;
pub const MODEL_YAW_CORRECTION: f32 = std::f32::consts::PI;

pub const POV_HEIGHT: f32 = 2.0;
pub const POV_FORWARD_OFFSET: f32 = 1.5;
pub const POV_LOOK_AHEAD: f32 = 50.0;
pub const POV_DIR_LERP: f32 = 0.12;

pub const TRAIL_MAX_POINTS: usize = 10;
pub const TRAIL_MIN_DISTANCE: f32 = 1.0;

pub const SPEED_MIN: f32 = 0.25;
pub const SPEED_MAX: f32 = 8.0;

pub const WINDOW_WIDTH: f32 = 1280.0;
pub const WINDOW_HEIGHT: f32 = 720.0;
