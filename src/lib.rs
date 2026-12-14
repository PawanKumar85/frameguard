//! Theme Video Signal SDK: decoupled MAE, SSIM, Luma, and Bitstream analyzers.

pub mod bitstream;
pub mod luma;
pub mod mae;
pub mod ssim;

pub use bitstream::{classify_bitstream_signals, BitstreamSignals};
pub use luma::{analyze_luma, compute_luma_stats, LumaStats};
pub use mae::{compute_zone_mae, MaeResult};
pub use ssim::{compute_zone_mae_and_ssim, evaluate_zones_in_place, ZoneEvalResult};

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identical_frames_are_static_with_ssim_one() {
        let frame = vec![120u8; 40 * 30];
        let mut pref = Vec::new();
        let res = evaluate_zones_in_place(
            &frame, &frame, 40, 30, 3, 3, 0.995, 2.0, 0.80, 6, 0.015, 0, &mut pref,
        );
        assert!(res.is_static_frame);
        assert_eq!(res.static_zones, 9);
        assert_eq!(res.active_zones, 9);
    }

    #[test]
    fn moving_frames_clear_static_flag() {
        let prev = vec![20u8; 40 * 30];
        let curr = vec![200u8; 40 * 30];
        let mut pref = Vec::new();
        let res = evaluate_zones_in_place(
            &prev, &curr, 40, 30, 3, 3, 0.995, 2.0, 0.80, 6, 0.015, 0, &mut pref,
        );
        assert!(!res.is_static_frame);
        assert_eq!(res.static_zones, 0);
    }

    #[test]
    fn luma_detects_black_frame() {
        let dark = vec![4u8; 64];
        let stats = analyze_luma(&dark, 18.0, 5.0);
        assert!(stats.is_black);

        let bright = vec![150u8; 64];
        assert!(!analyze_luma(&bright, 18.0, 5.0).is_black);
    }

    #[test]
    fn bitstream_detects_packet_error_and_green_screen() {
        let sig = classify_bitstream_signals(1, 0, 0.80, 0.0, 1.0, 5.0);
        assert!(sig.has_bitstream_err);
        assert!(sig.is_green);
        assert!(sig.is_glitch);

        let clean = classify_bitstream_signals(0, 0, 0.10, 0.05, 1.2, 5.0);
        assert!(!clean.has_bitstream_err);
        assert!(!clean.is_green);
        assert!(!clean.is_glitch);
    }
}
