//! Structural Similarity Index (SSIM) and grid zone freeze evaluator.

use crate::mae::compute_zone_mae;

/// Output of evaluating all grid zones between two consecutive grayscale frames.
#[derive(Debug, Clone, PartialEq)]
pub struct ZoneEvalResult {
    pub static_zones: usize,
    pub active_zones: usize,
    pub freeze_ratio: f64,
    pub is_static_frame: bool,
    pub zone_states: Vec<bool>,
}

/// Compute MAE + O(1) prefix-sum SSIM for a single rectangular zone.
#[allow(clippy::too_many_arguments)]
pub fn compute_zone_mae_and_ssim(
    prev: &[u8], curr: &[u8], frame_w: usize,
    x0: usize, x1: usize, y0: usize, y1: usize,
    mae_threshold: f64, motion_pixel_delta: u32, max_motion_ratio: f64,
    pref: &mut Vec<(u64, u64, u64, u64, u64)>,
) -> (f64, f64) {
    let zw = x1.saturating_sub(x0);
    let zh = y1.saturating_sub(y0);
    if zw == 0 || zh == 0 { return (0.0, 1.0); }

    let mae_res = compute_zone_mae(prev, curr, frame_w, x0, x1, y0, y1, motion_pixel_delta);
    if mae_res.mae > mae_threshold || mae_res.motion_ratio > max_motion_ratio {
        return (mae_res.mae, 0.0);
    }

    let min_dim = zw.min(zh);
    let win = (if min_dim % 2 == 1 { min_dim } else { min_dim.saturating_sub(1) }).min(7);
    if win < 3 { return (mae_res.mae, 1.0); }

    // 2D prefix sums of (x, y, x^2, y^2, x*y); scratch Vec capacity is reused.
    let stride = zw + 1;
    let needed = (zh + 1) * stride;
    pref.resize(needed, (0, 0, 0, 0, 0));
    pref[..needed].fill((0, 0, 0, 0, 0));

    for ly in 0..zh {
        let frame_row = (y0 + ly) * frame_w;
        let cur_row = (ly + 1) * stride;
        let prev_row = ly * stride;
        let mut row_acc = (0u64, 0u64, 0u64, 0u64, 0u64);
        for lx in 0..zw {
            let p = prev[frame_row + x0 + lx] as u64;
            let c = curr[frame_row + x0 + lx] as u64;
            row_acc.0 += p;
            row_acc.1 += c;
            row_acc.2 += p * p;
            row_acc.3 += c * c;
            row_acc.4 += p * c;
            let up = pref[prev_row + lx + 1];
            pref[cur_row + lx + 1] = (
                up.0 + row_acc.0, up.1 + row_acc.1, up.2 + row_acc.2,
                up.3 + row_acc.3, up.4 + row_acc.4,
            );
        }
    }

    let np = (win * win) as f64;
    let cov_norm = np / (np - 1.0);
    let c1 = (0.01_f64 * 255.0).powi(2);
    let c2 = (0.03_f64 * 255.0).powi(2);
    let wy_max = zh - win + 1;
    let wx_max = zw - win + 1;
    let mut ssim_sum = 0.0_f64;

    for wy in 0..wy_max {
        let r0 = wy * stride;
        let r1 = (wy + win) * stride;
        for wx in 0..wx_max {
            let a = pref[r1 + wx + win];
            let b = pref[r0 + wx + win];
            let c = pref[r1 + wx];
            let d = pref[r0 + wx];
            let sx = (a.0 + d.0 - b.0 - c.0) as f64;
            let sy = (a.1 + d.1 - b.1 - c.1) as f64;
            let sxx = (a.2 + d.2 - b.2 - c.2) as f64;
            let syy = (a.3 + d.3 - b.3 - c.3) as f64;
            let sxy = (a.4 + d.4 - b.4 - c.4) as f64;
            let ux = sx / np;
            let uy = sy / np;
            let vx = (cov_norm * (sxx / np - ux * ux)).max(0.0);
            let vy = (cov_norm * (syy / np - uy * uy)).max(0.0);
            let vxy = cov_norm * (sxy / np - ux * uy);
            let num = (2.0 * ux * uy + c1) * (2.0 * vxy + c2);
            let den = (ux * ux + uy * uy + c1) * (vx + vy + c2);
            ssim_sum += num / den;
        }
    }

    (mae_res.mae, ssim_sum / ((wy_max * wx_max) as f64))
}

/// Evaluate all grid zones between two consecutive frames.
#[allow(clippy::too_many_arguments)]
pub fn evaluate_zones_in_place(
    prev: &[u8], curr: &[u8], width: usize, height: usize,
    grid_rows: usize, grid_cols: usize,
    ssim_threshold: f64, mae_threshold: f64, freeze_ratio: f64,
    motion_pixel_delta: u32, max_motion_ratio: f64, disabled_mask: u64,
    pref: &mut Vec<(u64, u64, u64, u64, u64)>,
) -> ZoneEvalResult {
    let mut static_zones = 0usize;
    let mut active_zones = 0usize;
    let total_zones = grid_rows * grid_cols;
    let mut zone_states = Vec::with_capacity(total_zones);

    for r in 0..grid_rows {
        let y0 = (r * height) / grid_rows;
        let y1 = ((r + 1) * height) / grid_rows;
        for c in 0..grid_cols {
            let idx = r * grid_cols + c;
            if idx < 64 && ((disabled_mask >> idx) & 1) != 0 {
                zone_states.push(false);
                continue;
            }
            active_zones += 1;
            let x0 = (c * width) / grid_cols;
            let x1 = ((c + 1) * width) / grid_cols;
            let (mae, score) = compute_zone_mae_and_ssim(
                prev, curr, width, x0, x1, y0, y1,
                mae_threshold, motion_pixel_delta, max_motion_ratio, pref,
            );
            let is_zone_static = score >= ssim_threshold && mae <= mae_threshold;
            if is_zone_static { static_zones += 1; }
            zone_states.push(is_zone_static);
        }
    }

    let ratio = if active_zones > 0 { static_zones as f64 / active_zones as f64 } else { 0.0 };
    ZoneEvalResult {
        static_zones, active_zones, freeze_ratio: ratio,
        is_static_frame: active_zones > 0 && ratio >= freeze_ratio,
        zone_states,
    }
}
