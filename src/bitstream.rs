//! Bitstream error and visual artifact (green screen / glitch) classifier.

/// Classified bitstream and visual corruption signals for a decoded frame.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BitstreamSignals {
    pub has_bitstream_err: bool,
    pub is_green: bool,
    pub is_glitch: bool,
}

/// Classify green-screen and glitch artifacts from decoder error flags and chroma/block metrics.
pub fn classify_bitstream_signals(
    decode_error_flags: i32,
    packet_errors: u32,
    green_ratio: f64,
    chroma_spike_ratio: f64,
    blockiness_ratio: f64,
    boundary_mean: f64,
) -> BitstreamSignals {
    let has_bitstream_err = decode_error_flags != 0 || packet_errors > 0;
    let is_green = green_ratio >= 0.75;
    let is_glitch = has_bitstream_err
        || (blockiness_ratio > 3.5 && boundary_mean > 14.0 && chroma_spike_ratio > 0.15);
    BitstreamSignals { has_bitstream_err, is_green, is_glitch }
}
