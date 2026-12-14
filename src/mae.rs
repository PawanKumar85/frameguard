//! Mean Absolute Error (MAE) and moving-pixel ratio analyzer for grayscale frame zones.

/// Result of comparing one rectangular zone between two consecutive grayscale frames.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct MaeResult {
    pub mae: f64,
    pub motion_ratio: f64,
}

/// Compute Mean Absolute Error and fraction of pixels exceeding `motion_pixel_delta`.
pub fn compute_zone_mae(
    prev: &[u8],
    curr: &[u8],
    frame_w: usize,
    x0: usize,
    x1: usize,
    y0: usize,
    y1: usize,
    motion_pixel_delta: u32,
) -> MaeResult {
    let zw = x1.saturating_sub(x0);
    let zh = y1.saturating_sub(y0);
    let total = zw * zh;
    if total == 0 {
        return MaeResult { mae: 0.0, motion_ratio: 0.0 };
    }

    let mut abs_diff_sum: u64 = 0;
    let mut moved_pixels: u64 = 0;
    for y in y0..y1 {
        let row_off = y * frame_w;
        for x in x0..x1 {
            let p = prev[row_off + x] as i32;
            let c = curr[row_off + x] as i32;
            let diff = (c - p).unsigned_abs();
            abs_diff_sum += diff as u64;
            if diff > motion_pixel_delta {
                moved_pixels += 1;
            }
        }
    }

    let count = total as f64;
    MaeResult {
        mae: (abs_diff_sum as f64) / count,
        motion_ratio: (moved_pixels as f64) / count,
    }
}
