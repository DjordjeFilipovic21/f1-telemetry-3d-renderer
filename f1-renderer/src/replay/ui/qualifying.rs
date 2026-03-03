use bevy::prelude::*;
use bevy_egui::{egui, EguiContexts};

use crate::replay::data::{QualifyingFrame, QualifyingSegment};
use crate::replay::rendering::charts::{draw_chart, ChartSeries};
use crate::replay::state::{
    CameraState, PlaybackState, QualifyingResources, QualifyingUiState, TrailState,
};
use crate::replay::ui::common::draw_playback_controls;

pub fn qualifying_ui_system(
    mut contexts: EguiContexts,
    mut playback: ResMut<PlaybackState>,
    qualifying: Option<ResMut<QualifyingResources>>,
    mut camera_state: ResMut<CameraState>,
    mut ui_state: ResMut<QualifyingUiState>,
    mut trails: ResMut<TrailState>,
) {
    let Some(mut qualifying) = qualifying else {
        return;
    };

    egui::SidePanel::left("qualifying_results")
        .resizable(false)
        .default_width(300.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Qualifying Results");
            ui.separator();

            let mut changed = false;

            let mut results = qualifying.data.results.clone();
            results.sort_by_key(|r| r.position);
            for result in results {
                let color = egui::Color32::from_rgb(result.color.0, result.color.1, result.color.2);
                let selected = qualifying
                    .selected_driver
                    .as_ref()
                    .map(|d| d == &result.code)
                    .unwrap_or(false);
                let label = format!("P{:>2}  {}", result.position, result.code);
                let response =
                    ui.selectable_label(selected, egui::RichText::new(label).color(color));
                if response.clicked() {
                    qualifying.selected_driver = Some(result.code.clone());
                    ui_state.show_segment_selector = true;
                    changed = true;
                }

                let q_line = format!(
                    "Q1: {}  Q2: {}  Q3: {}",
                    result.q1.clone().unwrap_or_else(|| "-".to_string()),
                    result.q2.clone().unwrap_or_else(|| "-".to_string()),
                    result.q3.clone().unwrap_or_else(|| "-".to_string())
                );
                ui.label(egui::RichText::new(q_line).small());
                ui.separator();
            }

            if ui_state.show_segment_selector {
                ui.heading("Segment");
                if let Some(driver) = qualifying.selected_driver.clone() {
                    let available_segments = available_segments_for_driver(&qualifying, &driver);
                    ui.horizontal(|ui| {
                        for segment in available_segments {
                            let is_selected = qualifying.selected_segment == segment;
                            if ui.selectable_label(is_selected, segment.as_str()).clicked() {
                                qualifying.selected_segment = segment;
                                changed = true;
                            }
                        }
                    });
                }
            }

            if changed {
                apply_qualifying_selection(
                    &mut qualifying,
                    &mut playback,
                    &mut camera_state,
                    &mut trails,
                );
            }
        });

    egui::TopBottomPanel::bottom("qualifying_playback")
        .resizable(false)
        .default_height(90.0)
        .show(contexts.ctx_mut(), |ui| {
            draw_playback_controls(ui, &mut playback);
        });

    egui::SidePanel::right("qualifying_telemetry")
        .resizable(false)
        .default_width(420.0)
        .show(contexts.ctx_mut(), |ui| {
            ui.heading("Qualifying Telemetry");
            ui.separator();

            if qualifying.loaded_frames.is_empty() {
                ui.label("Select a driver and segment to load telemetry.");
                return;
            }

            ui.horizontal(|ui| {
                ui.label(format!(
                    "Driver: {}  Segment: {}",
                    qualifying
                        .selected_driver
                        .clone()
                        .unwrap_or_else(|| "N/A".to_string()),
                    qualifying.selected_segment.as_str()
                ));

                let response =
                    ui.checkbox(&mut qualifying.compare_enabled, "Compare with fastest Q3");
                if response.changed() {
                    apply_qualifying_selection(
                        &mut qualifying,
                        &mut playback,
                        &mut camera_state,
                        &mut trails,
                    );
                }
            });

            let frame_idx = qualifying
                .loaded_frames
                .partition_point(|f| f.t < playback.current_time)
                .min(qualifying.loaded_frames.len().saturating_sub(1));
            let frame = &qualifying.loaded_frames[frame_idx];

            ui.label(format!("Speed: {:.1} km/h", frame.telemetry.speed));
            ui.label(format!("Gear: {}", frame.telemetry.gear));
            ui.label(format!("Throttle: {:.1}%", frame.telemetry.throttle));
            ui.label(format!("Brake: {:.1}%", frame.telemetry.brake));
            ui.label(format!("DRS: {}", frame.telemetry.drs));

            if let Some(driver) = qualifying
                .selected_driver
                .as_ref()
                .and_then(|d| qualifying.data.telemetry.get(d))
                .and_then(|d| d.segment(qualifying.selected_segment))
            {
                if let Some(sectors) = &driver.sector_times {
                    ui.separator();
                    ui.label("Sectors");
                    ui.label(format!(
                        "S1: {}  S2: {}  S3: {}",
                        opt_secs(sectors.sector1),
                        opt_secs(sectors.sector2),
                        opt_secs(sectors.sector3)
                    ));
                }
            }

            ui.separator();

            let speed_primary =
                series_from_frames(&qualifying.loaded_frames, |f| f.telemetry.speed);
            let speed_cmp = if qualifying.compare_enabled {
                Some(series_from_frames(&qualifying.comparison_frames, |f| {
                    f.telemetry.speed
                }))
            } else {
                None
            };
            let drs_windows =
                drs_windows_rel_dist(&qualifying.loaded_frames, &qualifying.drs_zones);
            draw_chart(
                ui,
                "Speed",
                0.0,
                qualifying.lap_distance_max.max(1.0),
                qualifying.data.min_speed.min(0.0),
                qualifying.data.max_speed.max(350.0),
                ChartSeries {
                    samples: &speed_primary,
                    color: egui::Color32::LIGHT_BLUE,
                },
                speed_cmp.as_ref().map(|s| ChartSeries {
                    samples: s,
                    color: egui::Color32::YELLOW,
                }),
                Some(&drs_windows),
            );

            let gear_primary =
                series_from_frames(&qualifying.loaded_frames, |f| f.telemetry.gear as f32);
            let gear_cmp = if qualifying.compare_enabled {
                Some(series_from_frames(&qualifying.comparison_frames, |f| {
                    f.telemetry.gear as f32
                }))
            } else {
                None
            };
            draw_chart(
                ui,
                "Gear",
                0.0,
                qualifying.lap_distance_max.max(1.0),
                0.0,
                8.0,
                ChartSeries {
                    samples: &gear_primary,
                    color: egui::Color32::from_rgb(220, 180, 80),
                },
                gear_cmp.as_ref().map(|s| ChartSeries {
                    samples: s,
                    color: egui::Color32::YELLOW,
                }),
                None,
            );

            let throttle_primary =
                series_from_frames(&qualifying.loaded_frames, |f| f.telemetry.throttle);
            let throttle_cmp = if qualifying.compare_enabled {
                Some(series_from_frames(&qualifying.comparison_frames, |f| {
                    f.telemetry.throttle
                }))
            } else {
                None
            };
            draw_chart(
                ui,
                "Throttle/Brake",
                0.0,
                qualifying.lap_distance_max.max(1.0),
                0.0,
                100.0,
                ChartSeries {
                    samples: &throttle_primary,
                    color: egui::Color32::GREEN,
                },
                throttle_cmp.as_ref().map(|s| ChartSeries {
                    samples: s,
                    color: egui::Color32::LIGHT_GREEN,
                }),
                None,
            );

            let brake_primary =
                series_from_frames(&qualifying.loaded_frames, |f| f.telemetry.brake);
            let brake_cmp = if qualifying.compare_enabled {
                Some(series_from_frames(&qualifying.comparison_frames, |f| {
                    f.telemetry.brake
                }))
            } else {
                None
            };
            draw_chart(
                ui,
                "Brake",
                0.0,
                qualifying.lap_distance_max.max(1.0),
                0.0,
                100.0,
                ChartSeries {
                    samples: &brake_primary,
                    color: egui::Color32::RED,
                },
                brake_cmp.as_ref().map(|s| ChartSeries {
                    samples: s,
                    color: egui::Color32::LIGHT_RED,
                }),
                None,
            );
        });
}

pub fn init_qualifying_selection(
    qualifying: &mut QualifyingResources,
    playback: &mut PlaybackState,
    camera_state: &mut CameraState,
) {
    if qualifying.selected_driver.is_none() {
        if let Some(best) = qualifying.data.results.iter().min_by_key(|r| r.position) {
            qualifying.selected_driver = Some(best.code.clone());
        }
    }

    if let Some(driver) = qualifying.selected_driver.clone() {
        let available = available_segments_for_driver(qualifying, &driver);
        if let Some(first) = available.first().copied() {
            if !available.contains(&qualifying.selected_segment) {
                qualifying.selected_segment = first;
            }
        }
    }

    let mut fake_trails = TrailState::new(0, 0.0);
    apply_qualifying_selection(qualifying, playback, camera_state, &mut fake_trails);
}

fn available_segments_for_driver(
    qualifying: &QualifyingResources,
    driver: &str,
) -> Vec<QualifyingSegment> {
    let mut out = Vec::new();
    let Some(driver_data) = qualifying.data.telemetry.get(driver) else {
        return out;
    };

    for segment in QualifyingSegment::all() {
        if driver_data
            .segment(segment)
            .map(|s| !s.frames.is_empty())
            .unwrap_or(false)
        {
            out.push(segment);
        }
    }
    out
}

fn apply_qualifying_selection(
    qualifying: &mut QualifyingResources,
    playback: &mut PlaybackState,
    camera_state: &mut CameraState,
    trails: &mut TrailState,
) {
    let Some(driver) = qualifying.selected_driver.clone() else {
        qualifying.loaded_frames.clear();
        qualifying.comparison_frames.clear();
        qualifying.drs_zones.clear();
        qualifying.lap_max_time = 0.0;
        qualifying.lap_distance_max = 1.0;
        playback.max_time = 0.0;
        playback.current_time = 0.0;
        return;
    };

    let segment = qualifying.selected_segment;

    if let Some(driver_data) = qualifying.data.telemetry.get(&driver) {
        if let Some(segment_data) = driver_data.segment(segment) {
            qualifying.loaded_frames = segment_data.frames.clone();
            qualifying.drs_zones = segment_data.drs_zones.clone();
        } else {
            qualifying.loaded_frames.clear();
            qualifying.drs_zones.clear();
        }
    }

    qualifying.lap_max_time = qualifying.loaded_frames.last().map(|f| f.t).unwrap_or(0.0);

    qualifying.lap_distance_max = qualifying
        .loaded_frames
        .iter()
        .map(|f| f.telemetry.rel_dist.max(f.telemetry.dist))
        .fold(0.0f32, f32::max)
        .max(1.0);

    qualifying.comparison_driver = None;
    qualifying.comparison_frames.clear();

    if qualifying.compare_enabled {
        if let Some(fastest) = qualifying.data.results.iter().min_by_key(|r| r.position) {
            if fastest.code != driver || segment != QualifyingSegment::Q3 {
                if let Some(fastest_data) = qualifying
                    .data
                    .telemetry
                    .get(&fastest.code)
                    .and_then(|d| d.segment(QualifyingSegment::Q3))
                {
                    if !fastest_data.frames.is_empty() {
                        qualifying.comparison_driver = Some(fastest.code.clone());
                        qualifying.comparison_frames = fastest_data.frames.clone();
                    }
                }
            }
        }
    }

    playback.max_time = qualifying.lap_max_time;
    playback.current_time = playback.current_time.clamp(0.0, playback.max_time.max(0.0));
    playback.paused = false;

    camera_state.target_driver = Some(driver);

    trails.points.clear();
    trails.last_points.clear();
}

fn series_from_frames(
    frames: &[QualifyingFrame],
    y_fn: impl Fn(&QualifyingFrame) -> f32,
) -> Vec<(f32, f32)> {
    if frames.is_empty() {
        return Vec::new();
    }
    let mut out = Vec::with_capacity(frames.len());
    for frame in frames.iter().step_by(2) {
        out.push((
            frame.telemetry.rel_dist.max(frame.telemetry.dist),
            y_fn(frame),
        ));
    }
    out
}

fn drs_windows_rel_dist(
    frames: &[QualifyingFrame],
    zones: &[crate::replay::data::DrsZone],
) -> Vec<(f32, f32)> {
    let mut out = Vec::new();
    for zone in zones {
        let start = closest_rel_dist_for_dist(frames, zone.zone_start);
        let end_dist = zone.zone_end.unwrap_or(zone.zone_start);
        let end = closest_rel_dist_for_dist(frames, end_dist);
        out.push((start, end));
    }
    out
}

fn closest_rel_dist_for_dist(frames: &[QualifyingFrame], dist: f32) -> f32 {
    frames
        .iter()
        .min_by(|a, b| {
            let da = (a.telemetry.dist - dist).abs();
            let db = (b.telemetry.dist - dist).abs();
            da.total_cmp(&db)
        })
        .map(|f| f.telemetry.rel_dist.max(f.telemetry.dist))
        .unwrap_or(0.0)
}

fn opt_secs(v: Option<f32>) -> String {
    v.map(|x| format!("{x:.3}s"))
        .unwrap_or_else(|| "-".to_string())
}
