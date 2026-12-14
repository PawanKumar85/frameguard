//! Luma brightness & contrast analyzer for black screen detection.

/// Luma statistics for a grayscale frame.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct LumaStats {
    pub mean: f64,
    pub std_dev: f64,
    pub is_black: bool,
}

/// Compute mean and standard deviation of luma pixels (`0..=255`).
pub fn compute_luma_stats(gray: &[u8]) -> (f64, f64) {
    if gray.is_empty() { return (255.0, 0.0); }
    let mut sum: u64 = 0;
    let mut sum_sq: u64 = 0;
    for &px in gray {
        let v = px as u64;
        sum += v;
        sum_sq += v * v;
    }
    let n = gray.len() as f64;
    let mean = sum as f64 / n;
    let var = (sum_sq as f64 / n - mean * mean).max(0.0);
    (mean, var.sqrt())
}

/// Evaluate whether a grayscale frame represents a black screen.
pub fn analyze_luma(gray: &[u8], max_mean: f64, max_std: f64) -> LumaStats {
    let (mean, std_dev) = compute_luma_stats(gray);
    LumaStats { mean, std_dev, is_black: mean < max_mean && std_dev < max_std }
}
