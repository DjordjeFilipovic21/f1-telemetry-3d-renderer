use bevy::prelude::*;

use crate::replay::constants::*;
use crate::replay::data::{QualifyingFrame, RaceReplayData, TrackLayout};
use crate::replay::geometry::apex::detect_apex_markers;
use crate::replay::state::TrackGeometry;

#[derive(Clone, Copy)]
struct AlignmentSolution {
    objective: f32,
    shape_rmse: f32,
    containment_ratio: f32,
    width_cost: f32,
    scale: f32,
    angle: f32,
    translation: Vec2,
    mirror_x: bool,
}

impl AlignmentSolution {
    fn invalid(mirror_x: bool) -> Self {
        Self {
            objective: f32::INFINITY,
            shape_rmse: f32::INFINITY,
            containment_ratio: 0.0,
            width_cost: f32::INFINITY,
            scale: 1.0,
            angle: 0.0,
            translation: Vec2::ZERO,
            mirror_x,
        }
    }
}

#[derive(Clone, Copy)]
struct TrackBuildMetrics {
    containment_ratio: f32,
}

struct LoopData {
    points: Vec<Vec2>,
    segment_lengths: Vec<f32>,
    cumulative_starts: Vec<f32>,
    total_length: f32,
}

impl LoopData {
    fn from_points(points: &[Vec2]) -> Option<Self> {
        if points.len() < 3 {
            return None;
        }
        let mut open = points.to_vec();
        if open
            .first()
            .zip(open.last())
            .map(|(a, b)| a.distance_squared(*b) <= 1e-6)
            .unwrap_or(false)
        {
            open.pop();
        }
        if open.len() < 3 {
            return None;
        }

        let n = open.len();
        let mut segment_lengths = Vec::with_capacity(n);
        let mut cumulative_starts = Vec::with_capacity(n);
        let mut total = 0.0;
        for i in 0..n {
            cumulative_starts.push(total);
            let len = open[i].distance(open[(i + 1) % n]);
            segment_lengths.push(len);
            total += len;
        }
        if total <= 1e-6 {
            return None;
        }

        Some(Self {
            points: open,
            segment_lengths,
            cumulative_starts,
            total_length: total,
        })
    }
}

#[derive(Clone, Copy)]
struct ProjectionSample {
    s: f32,
    abs_lateral: f32,
}

struct WidthFitResult {
    bins: Vec<f32>,
    containment_ratio: f32,
    mean_half_width: f32,
}

struct DynamicWidthResult {
    half_widths_open: Vec<f32>,
    metrics: TrackBuildMetrics,
}

pub fn map_track_pos(x: f32, y: f32) -> Vec3 {
    Vec3::new(
        x * TRACK_FLIP_X * TRACK_SCALE,
        0.0,
        y * TRACK_FLIP_Z * TRACK_SCALE,
    )
}

pub fn build_track_geometry_for_race(
    data: &RaceReplayData,
    track_slug: Option<&str>,
) -> TrackGeometry {
    let reference = extract_reference_lap_center(data);
    build_track_geometry_from_reference(reference, track_slug)
}

pub fn build_track_geometry_for_qualifying(
    frames: &[QualifyingFrame],
    track_slug: Option<&str>,
) -> TrackGeometry {
    let mut reference = Vec::with_capacity(frames.len());
    for frame in frames {
        reference.push(map_track_pos(frame.telemetry.x, frame.telemetry.y));
    }
    close_loop_vec3(&mut reference);
    build_track_geometry_from_reference(reference, track_slug)
}

pub fn build_track_geometry_from_reference(
    reference_center: Vec<Vec3>,
    track_slug: Option<&str>,
) -> TrackGeometry {
    if reference_center.len() < 3 {
        return TrackGeometry::default();
    }

    let selected_slug = track_slug
        .map(normalize_track_slug)
        .filter(|slug| !slug.is_empty())
        .unwrap_or_else(|| "none".to_string());

    if selected_slug != "none" {
        if let Some(geo_center) = load_geojson_centerline(&selected_slug) {
            if let Some((aligned_center, fit)) =
                align_centerline_to_reference(&geo_center, &reference_center)
            {
                if let Some(width_result) =
                    compute_dynamic_half_widths(&aligned_center, &reference_center)
                {
                    let geometry = build_track_geometry_from_center(
                        aligned_center,
                        Some(width_result.half_widths_open.clone()),
                    );
                    log_track_fit_diagnostics(
                        &selected_slug,
                        "geojson-aligned",
                        width_result.metrics.containment_ratio,
                        fit.shape_rmse,
                        &width_result.half_widths_open,
                    );
                    return geometry;
                }
            }
        }
    }

    let fallback_half_width = TRACK_WIDTH_FALLBACK * 0.5;
    let reference_open = open_loop_vec3(&reference_center);
    let fallback_widths = vec![fallback_half_width; reference_open.len()];
    let fallback_geometry =
        build_track_geometry_from_center(reference_center, Some(fallback_widths.clone()));
    log_track_fit_diagnostics(
        &selected_slug,
        "telemetry-fallback",
        1.0,
        0.0,
        &fallback_widths,
    );
    fallback_geometry
}

fn extract_reference_lap_center(data: &RaceReplayData) -> Vec<Vec3> {
    let Some(first_frame) = data.frames.first() else {
        return Vec::new();
    };
    let Some(reference_driver) = first_frame.drivers.keys().next().cloned() else {
        return Vec::new();
    };

    let mut center = Vec::new();
    let mut target_lap: Option<i32> = None;

    for (idx, frame) in data.frames.iter().enumerate() {
        let Some(driver) = frame.drivers.get(&reference_driver) else {
            continue;
        };

        let lap = driver.lap.round() as i32;
        if target_lap.is_none() {
            target_lap = Some(lap);
        }
        if Some(lap) != target_lap {
            if !center.is_empty() {
                break;
            }
            continue;
        }

        if idx % TRACK_SAMPLE_STRIDE == 0 {
            center.push(map_track_pos(driver.x, driver.y));
        }
    }

    close_loop_vec3(&mut center);
    center
}

fn build_track_geometry_from_center(
    center: Vec<Vec3>,
    half_widths_open: Option<Vec<f32>>,
) -> TrackGeometry {
    let open_center = open_loop_vec3(&center);
    if open_center.len() < 3 {
        return TrackGeometry::default();
    }

    let mut local_half_widths = half_widths_open
        .filter(|w| w.len() == open_center.len())
        .unwrap_or_else(|| vec![TRACK_WIDTH_FALLBACK * 0.5; open_center.len()]);
    for width in &mut local_half_widths {
        *width = width.clamp(TRACK_HALF_WIDTH_MIN, TRACK_HALF_WIDTH_MAX);
    }

    let signed_area = signed_area_xz(&open_center);
    let flip_normals = signed_area > 0.0;

    let mut inner_open = Vec::with_capacity(open_center.len());
    let mut outer_open = Vec::with_capacity(open_center.len());
    let n = open_center.len();

    for i in 0..n {
        let prev = open_center[(i + n - 1) % n];
        let next = open_center[(i + 1) % n];
        let tangent = (next - prev).normalize_or_zero();
        let mut normal = Vec3::new(-tangent.z, 0.0, tangent.x);
        if flip_normals {
            normal = -normal;
        }
        let half_width = local_half_widths[i];
        inner_open.push(open_center[i] - normal * half_width);
        outer_open.push(open_center[i] + normal * half_width);
    }

    let apexes = detect_apex_markers(&open_center, &inner_open, &outer_open);

    let mut center_closed = open_center.clone();
    close_loop_vec3(&mut center_closed);
    let mut half_widths_closed = local_half_widths.clone();
    if let Some(first) = local_half_widths.first().copied() {
        half_widths_closed.push(first);
    }

    let mut inner = inner_open;
    let mut outer = outer_open;
    close_loop_vec3(&mut inner);
    close_loop_vec3(&mut outer);

    let (bounds_min, bounds_max) = compute_bounds(&center_closed, &inner, &outer);
    let view_center = (bounds_min + bounds_max) * 0.5;
    let view_radius = (bounds_max - bounds_min).length() * 0.5;

    TrackGeometry {
        center: center_closed,
        half_widths: half_widths_closed,
        inner,
        outer,
        apexes,
        bounds_min,
        bounds_max,
        view_center,
        view_radius,
    }
}

fn load_geojson_centerline(track_slug: &str) -> Option<Vec<Vec3>> {
    let path = std::path::PathBuf::from("assets")
        .join("tracks")
        .join(format!("{track_slug}.geojson"));

    let layout = match TrackLayout::load_from_file(path.as_path()) {
        Ok(layout) => layout,
        Err(err) => {
            println!("Failed to load GeoJSON '{}': {err}", path.display());
            return None;
        }
    };

    let Some((lon0, lat0)) = layout.centerline.first().copied() else {
        return None;
    };
    let lat0_rad = lat0.to_radians();
    let lon_scale = EARTH_RADIUS_M * lat0_rad.cos();

    let mut center = Vec::with_capacity(layout.centerline.len());
    for (lon, lat) in layout.centerline {
        let x = (lon - lon0).to_radians() * lon_scale;
        let z = (lat - lat0).to_radians() * EARTH_RADIUS_M;
        center.push(Vec3::new(x, 0.0, z));
    }

    close_loop_vec3(&mut center);
    Some(center)
}

fn normalize_track_slug(raw: &str) -> String {
    let mut slug = String::new();
    let mut last_dash = false;
    for ch in raw.chars() {
        let c = ch.to_ascii_lowercase();
        if c.is_ascii_alphanumeric() {
            slug.push(c);
            last_dash = false;
        } else if !last_dash {
            slug.push('-');
            last_dash = true;
        }
    }
    slug.trim_matches('-').to_string()
}

fn align_centerline_to_reference(
    source_geo: &[Vec3],
    reference: &[Vec3],
) -> Option<(Vec<Vec3>, AlignmentSolution)> {
    if source_geo.len() < 3 || reference.len() < 3 {
        return None;
    }

    let source2: Vec<Vec2> = source_geo.iter().map(|p| Vec2::new(p.x, p.z)).collect();
    let target2: Vec<Vec2> = reference.iter().map(|p| Vec2::new(p.x, p.z)).collect();

    let source_samples = resample_closed_polyline(&source2, TRACK_ALIGN_SAMPLES)?;
    let target_samples = resample_closed_polyline(&target2, TRACK_ALIGN_SAMPLES)?;

    let mut best: Option<AlignmentSolution> = None;
    let n = source_samples.len();
    for mirror_x in [false, true] {
        for reverse in [false, true] {
            for offset in 0..n {
                let mut candidate =
                    fit_similarity(&source_samples, &target_samples, offset, reverse, mirror_x);
                if !candidate.shape_rmse.is_finite() {
                    continue;
                }

                let mapped_samples: Vec<Vec2> = source_samples
                    .iter()
                    .map(|&p| transform_vec2(p, &candidate))
                    .collect();
                let width_fit =
                    match compute_dynamic_half_width_bins(&mapped_samples, &target_samples) {
                        Some(result) => result,
                        None => continue,
                    };
                let deficiency = (TRACK_CONTAINMENT_TARGET - width_fit.containment_ratio).max(0.0);
                candidate.containment_ratio = width_fit.containment_ratio;
                candidate.width_cost = width_fit.mean_half_width;
                candidate.objective = candidate.shape_rmse
                    + ALIGNMENT_WIDTH_WEIGHT * candidate.width_cost
                    + ALIGNMENT_CONTAINMENT_PENALTY * deficiency * deficiency;

                if best
                    .as_ref()
                    .map(|current| candidate.objective < current.objective)
                    .unwrap_or(true)
                {
                    best = Some(candidate);
                }
            }
        }
    }

    let best = best?;
    let mut aligned = Vec::with_capacity(source2.len());
    for p in source2 {
        let mapped = transform_vec2(p, &best);
        aligned.push(Vec3::new(mapped.x, 0.0, mapped.y));
    }

    close_loop_vec3(&mut aligned);
    Some((aligned, best))
}

fn fit_similarity(
    source: &[Vec2],
    target: &[Vec2],
    offset: usize,
    reverse: bool,
    mirror_x: bool,
) -> AlignmentSolution {
    let n = source.len();
    let n_f = n as f32;

    let mut source_mean = Vec2::ZERO;
    let mut target_mean = Vec2::ZERO;
    for (i, target_point) in target.iter().enumerate().take(n) {
        source_mean += mapped_source_point(source, i, offset, reverse, mirror_x);
        target_mean += *target_point;
    }
    source_mean /= n_f;
    target_mean /= n_f;

    let mut dot = 0.0;
    let mut cross = 0.0;
    let mut source_energy = 0.0;
    for (i, target_point) in target.iter().enumerate().take(n) {
        let s = mapped_source_point(source, i, offset, reverse, mirror_x) - source_mean;
        let t = *target_point - target_mean;
        dot += s.dot(t);
        cross += s.x * t.y - s.y * t.x;
        source_energy += s.length_squared();
    }

    if source_energy <= 1e-6 {
        return AlignmentSolution::invalid(mirror_x);
    }

    let angle = cross.atan2(dot);
    let scale = dot.hypot(cross) / source_energy;
    let translation = target_mean - rotate_vec2(source_mean, angle) * scale;

    let mut error = 0.0;
    for (i, target_point) in target.iter().enumerate().take(n) {
        let mut p = mapped_source_point(source, i, offset, reverse, mirror_x);
        p = rotate_vec2(p, angle) * scale + translation;
        error += p.distance_squared(*target_point);
    }

    let rmse = (error / n_f).sqrt();
    AlignmentSolution {
        objective: rmse,
        shape_rmse: rmse,
        containment_ratio: 0.0,
        width_cost: TRACK_WIDTH_FALLBACK * 0.5,
        scale,
        angle,
        translation,
        mirror_x,
    }
}

fn mapped_source_point(
    source: &[Vec2],
    idx: usize,
    offset: usize,
    reverse: bool,
    mirror_x: bool,
) -> Vec2 {
    let n = source.len();
    let src_idx = if reverse {
        (n + offset - (idx % n)) % n
    } else {
        (idx + offset) % n
    };
    let mut p = source[src_idx];
    if mirror_x {
        p.x = -p.x;
    }
    p
}

fn transform_vec2(mut point: Vec2, solution: &AlignmentSolution) -> Vec2 {
    if solution.mirror_x {
        point.x = -point.x;
    }
    rotate_vec2(point, solution.angle) * solution.scale + solution.translation
}

fn rotate_vec2(v: Vec2, angle: f32) -> Vec2 {
    let (sin, cos) = angle.sin_cos();
    Vec2::new(cos * v.x - sin * v.y, sin * v.x + cos * v.y)
}

fn resample_closed_polyline(points: &[Vec2], sample_count: usize) -> Option<Vec<Vec2>> {
    if points.len() < 3 || sample_count < 8 {
        return None;
    }

    let mut base = points.to_vec();
    if base
        .first()
        .zip(base.last())
        .map(|(a, b)| a.distance_squared(*b) <= 1e-6)
        .unwrap_or(false)
    {
        base.pop();
    }
    if base.len() < 3 {
        return None;
    }

    let n = base.len();
    let mut lengths = Vec::with_capacity(n);
    let mut total = 0.0;
    for i in 0..n {
        let len = base[i].distance(base[(i + 1) % n]);
        lengths.push(len);
        total += len;
    }
    if total <= 1e-6 {
        return None;
    }

    let mut out = Vec::with_capacity(sample_count);
    let mut seg_idx = 0usize;
    let mut seg_start = base[0];
    let mut seg_end = base[1 % n];
    let mut seg_len = lengths[0];
    let mut traveled = 0.0;

    for i in 0..sample_count {
        let target_dist = (i as f32 / sample_count as f32) * total;

        while traveled + seg_len < target_dist {
            traveled += seg_len;
            seg_idx = (seg_idx + 1) % n;
            seg_start = base[seg_idx];
            seg_end = base[(seg_idx + 1) % n];
            seg_len = lengths[seg_idx];
            if seg_len <= 1e-6 {
                break;
            }
        }

        let t = if seg_len > 1e-6 {
            ((target_dist - traveled) / seg_len).clamp(0.0, 1.0)
        } else {
            0.0
        };
        out.push(seg_start.lerp(seg_end, t));
    }

    Some(out)
}

fn compute_dynamic_half_widths(center: &[Vec3], lap: &[Vec3]) -> Option<DynamicWidthResult> {
    let center2: Vec<Vec2> = open_loop_vec3(center)
        .iter()
        .map(|p| Vec2::new(p.x, p.z))
        .collect();
    let lap2: Vec<Vec2> = open_loop_vec3(lap)
        .iter()
        .map(|p| Vec2::new(p.x, p.z))
        .collect();
    let width_fit = compute_dynamic_half_width_bins(&center2, &lap2)?;
    let half_widths_open = map_half_width_bins_to_centerline(&center2, &width_fit.bins)?;
    Some(DynamicWidthResult {
        half_widths_open,
        metrics: TrackBuildMetrics {
            containment_ratio: width_fit.containment_ratio,
        },
    })
}

fn compute_dynamic_half_width_bins(center: &[Vec2], lap: &[Vec2]) -> Option<WidthFitResult> {
    let projections = project_points_onto_centerline(lap, center)?;

    let mut samples_per_bin: Vec<Vec<f32>> = vec![Vec::new(); TRACK_WIDTH_BINS];
    for sample in &projections {
        let idx = s_to_bin_index(sample.s, TRACK_WIDTH_BINS);
        samples_per_bin[idx].push(sample.abs_lateral);
    }

    let mut widths = vec![0.0; TRACK_WIDTH_BINS];
    let mut filled = vec![false; TRACK_WIDTH_BINS];
    for (idx, bucket) in samples_per_bin.iter_mut().enumerate() {
        if bucket.is_empty() {
            continue;
        }
        widths[idx] = percentile(bucket, 0.95) + TRACK_WIDTH_MARGIN;
        filled[idx] = true;
    }

    fill_empty_bins_circular(&mut widths, &filled, TRACK_WIDTH_FALLBACK * 0.5);
    smooth_circular_widths(&mut widths);
    smooth_circular_widths(&mut widths);

    for width in &mut widths {
        *width = width.clamp(TRACK_HALF_WIDTH_MIN, TRACK_HALF_WIDTH_MAX);
    }

    let mut containment_ratio = containment_ratio_from_bins(&projections, &widths);
    if containment_ratio < TRACK_CONTAINMENT_TARGET {
        for _ in 0..TRACK_INFLATE_STEPS_MAX {
            if containment_ratio >= TRACK_CONTAINMENT_TARGET {
                break;
            }
            for width in &mut widths {
                *width = (*width * TRACK_INFLATE_FACTOR)
                    .clamp(TRACK_HALF_WIDTH_MIN, TRACK_HALF_WIDTH_MAX);
            }
            containment_ratio = containment_ratio_from_bins(&projections, &widths);
        }
    }

    let mean_half_width = widths.iter().sum::<f32>() / widths.len() as f32;
    Some(WidthFitResult {
        bins: widths,
        containment_ratio,
        mean_half_width,
    })
}

fn map_half_width_bins_to_centerline(center_open: &[Vec2], bins: &[f32]) -> Option<Vec<f32>> {
    let loop_data = LoopData::from_points(center_open)?;
    let mut widths = Vec::with_capacity(loop_data.points.len());
    for start_len in &loop_data.cumulative_starts {
        let s = if loop_data.total_length > 0.0 {
            *start_len / loop_data.total_length
        } else {
            0.0
        };
        widths.push(width_at_s(bins, s));
    }
    Some(widths)
}

fn project_points_onto_centerline(
    points: &[Vec2],
    centerline: &[Vec2],
) -> Option<Vec<ProjectionSample>> {
    let loop_data = LoopData::from_points(centerline)?;
    let mut projections = Vec::with_capacity(points.len());
    for point in points {
        if let Some(projected) = project_point_to_loop(*point, &loop_data) {
            projections.push(projected);
        }
    }
    if projections.is_empty() {
        None
    } else {
        Some(projections)
    }
}

fn project_point_to_loop(point: Vec2, loop_data: &LoopData) -> Option<ProjectionSample> {
    let n = loop_data.points.len();
    if n < 3 {
        return None;
    }

    let mut best_dist2 = f32::INFINITY;
    let mut best_sample: Option<ProjectionSample> = None;

    for i in 0..n {
        let a = loop_data.points[i];
        let b = loop_data.points[(i + 1) % n];
        let ab = b - a;
        let len2 = ab.length_squared();
        if len2 <= 1e-9 {
            continue;
        }

        let t = ((point - a).dot(ab) / len2).clamp(0.0, 1.0);
        let projected = a + ab * t;
        let diff = point - projected;
        let dist2 = diff.length_squared();
        if dist2 >= best_dist2 {
            continue;
        }

        let seg_len = loop_data.segment_lengths[i];
        if seg_len <= 1e-9 {
            continue;
        }
        let s = ((loop_data.cumulative_starts[i] + seg_len * t) / loop_data.total_length)
            .rem_euclid(1.0);
        let tangent = ab / seg_len;
        let lateral = tangent.x * diff.y - tangent.y * diff.x;
        best_dist2 = dist2;
        best_sample = Some(ProjectionSample {
            s,
            abs_lateral: lateral.abs(),
        });
    }

    best_sample
}

fn s_to_bin_index(s: f32, bins: usize) -> usize {
    let wrapped = s.rem_euclid(1.0);
    let idx = (wrapped * bins as f32).floor() as usize;
    idx.min(bins.saturating_sub(1))
}

fn width_at_s(bins: &[f32], s: f32) -> f32 {
    if bins.is_empty() {
        return TRACK_WIDTH_FALLBACK * 0.5;
    }
    let wrapped = s.rem_euclid(1.0);
    let x = wrapped * bins.len() as f32;
    let i0 = x.floor() as usize % bins.len();
    let i1 = (i0 + 1) % bins.len();
    let t = x - x.floor();
    bins[i0] * (1.0 - t) + bins[i1] * t
}

fn percentile(values: &mut [f32], q: f32) -> f32 {
    if values.is_empty() {
        return 0.0;
    }
    values.sort_by(|a, b| a.total_cmp(b));
    let qq = q.clamp(0.0, 1.0);
    let pos = qq * (values.len().saturating_sub(1)) as f32;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        values[lo]
    } else {
        let t = pos - lo as f32;
        values[lo] * (1.0 - t) + values[hi] * t
    }
}

fn fill_empty_bins_circular(widths: &mut [f32], filled: &[bool], fallback: f32) {
    if widths.is_empty() {
        return;
    }
    if filled.iter().all(|v| !*v) {
        widths.fill(fallback);
        return;
    }

    let n = widths.len();
    for i in 0..n {
        if filled[i] {
            continue;
        }

        let mut left: Option<(usize, usize)> = None;
        let mut right: Option<(usize, usize)> = None;

        for step in 1..=n {
            let idx = (i + n - step) % n;
            if filled[idx] {
                left = Some((idx, step));
                break;
            }
        }
        for step in 1..=n {
            let idx = (i + step) % n;
            if filled[idx] {
                right = Some((idx, step));
                break;
            }
        }

        widths[i] = match (left, right) {
            (Some((li, ls)), Some((ri, rs))) if ls == rs => (widths[li] + widths[ri]) * 0.5,
            (Some((li, ls)), Some((_, rs))) if ls < rs => widths[li],
            (Some((_, _)), Some((ri, _))) => widths[ri],
            (Some((li, _)), None) => widths[li],
            (None, Some((ri, _))) => widths[ri],
            (None, None) => fallback,
        };
    }
}

fn smooth_circular_widths(widths: &mut [f32]) {
    if widths.len() < 3 {
        return;
    }
    let kernel: [(isize, f32); 5] = [(-2, 1.0), (-1, 2.0), (0, 3.0), (1, 2.0), (2, 1.0)];
    let n = widths.len() as isize;
    let src = widths.to_vec();
    for i in 0..widths.len() {
        let mut acc = 0.0;
        for (offset, w) in kernel {
            let idx = ((i as isize + offset).rem_euclid(n)) as usize;
            acc += src[idx] * w;
        }
        widths[i] = acc / 9.0;
    }
}

fn containment_ratio_from_bins(samples: &[ProjectionSample], bins: &[f32]) -> f32 {
    if samples.is_empty() {
        return 0.0;
    }
    let inside = samples
        .iter()
        .filter(|sample| sample.abs_lateral <= width_at_s(bins, sample.s))
        .count();
    inside as f32 / samples.len() as f32
}

pub fn open_loop_vec3(points: &[Vec3]) -> Vec<Vec3> {
    let mut open = points.to_vec();
    if open
        .first()
        .zip(open.last())
        .map(|(a, b)| a.distance_squared(*b) <= 0.01)
        .unwrap_or(false)
    {
        open.pop();
    }
    open
}

pub fn close_loop_vec3(points: &mut Vec<Vec3>) {
    if let Some(first) = points.first().copied() {
        let should_close = points
            .last()
            .map(|p| p.distance_squared(first) > 0.01)
            .unwrap_or(true);
        if should_close {
            points.push(first);
        }
    }
}

fn summarize_widths(widths: &[f32]) -> (f32, f32, f32, f32) {
    if widths.is_empty() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    let mut sorted = widths.to_vec();
    sorted.sort_by(|a, b| a.total_cmp(b));
    let min = *sorted.first().unwrap_or(&0.0);
    let max = *sorted.last().unwrap_or(&0.0);
    let p50 = percentile_from_sorted(&sorted, 0.50);
    let p95 = percentile_from_sorted(&sorted, 0.95);
    (min, p50, p95, max)
}

fn percentile_from_sorted(sorted: &[f32], q: f32) -> f32 {
    if sorted.is_empty() {
        return 0.0;
    }
    let qq = q.clamp(0.0, 1.0);
    let pos = qq * (sorted.len().saturating_sub(1)) as f32;
    let lo = pos.floor() as usize;
    let hi = pos.ceil() as usize;
    if lo == hi {
        sorted[lo]
    } else {
        let t = pos - lo as f32;
        sorted[lo] * (1.0 - t) + sorted[hi] * t
    }
}

fn signed_area_xz(points: &[Vec3]) -> f32 {
    if points.len() < 3 {
        return 0.0;
    }
    let mut area = 0.0;
    for i in 0..points.len() - 1 {
        area += points[i].x * points[i + 1].z - points[i + 1].x * points[i].z;
    }
    area * 0.5
}

fn compute_bounds(center: &[Vec3], inner: &[Vec3], outer: &[Vec3]) -> (Vec3, Vec3) {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for p in center.iter().chain(inner).chain(outer) {
        min = min.min(*p);
        max = max.max(*p);
    }
    if !min.is_finite() || !max.is_finite() {
        (Vec3::ZERO, Vec3::ZERO)
    } else {
        (min, max)
    }
}

fn log_track_fit_diagnostics(
    track_slug: &str,
    mode: &str,
    containment_ratio: f32,
    shape_rmse: f32,
    widths: &[f32],
) {
    let (wmin, wp50, wp95, wmax) = summarize_widths(widths);
    println!(
        "Track alignment -> slug='{}', mode='{}', containment={:.1}%, fit_rmse={:.3}, width(min/p50/p95/max)={:.2}/{:.2}/{:.2}/{:.2}",
        track_slug,
        mode,
        containment_ratio * 100.0,
        shape_rmse,
        wmin,
        wp50,
        wp95,
        wmax
    );
    if containment_ratio < ALIGNMENT_WARNING_THRESHOLD {
        println!(
            "Warning: low track containment ({:.1}%). Verify GeoJSON selection and alignment.",
            containment_ratio * 100.0
        );
    }
}
