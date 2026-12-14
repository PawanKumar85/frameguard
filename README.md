# FrameGuard

**An open-source Rust SDK for video frame analysis and visual signal anomaly detection.**

FrameGuard provides reusable building blocks for analyzing decoded grayscale video frames. Its initial modules cover pixel-level motion analysis, structural similarity, luma statistics, and decoder/visual-artifact signal classification.

> **Project status:** Early development (0.1.0). APIs and detection thresholds may change. The current crate is an analysis library, not a complete streaming or alerting service.

## Features

- **MAE:** Mean Absolute Error and moving-pixel ratio for rectangular frame zones.
- **SSIM:** Structural Similarity analysis using reusable 2D prefix-sum buffers.
- **Grid evaluation:** Evaluate frame zones and calculate a static/freeze ratio.
- **Luma analysis:** Mean brightness, standard deviation, and threshold-based black-frame classification.
- **Bitstream signal classification:** Combine decoder error flags with supplied green-screen, chroma-spike, blockiness, and boundary metrics.

## Installation

When published to crates.io:

```toml
[dependencies]
frameguard = "0.1"
```

For now, use the repository directly:

```toml
[dependencies]
frameguard = { git = "https://github.com/PawanKumar85/frameguard" }
```

## Quick example

```rust
use frameguard::{analyze_luma, compute_zone_mae};

fn main() {
    let previous = vec![120_u8; 64 * 64];
    let current = vec![120_u8; 64 * 64];

    let motion = compute_zone_mae(
        &previous,
        &current,
        64,  // frame width
        0,   // x0
        64,  // x1
        0,   // y0
        64,  // y1
        5,   // pixel delta threshold
    );

    let luma = analyze_luma(&current, 18.0, 5.0);

    println!("MAE: {}", motion.mae);
    println!("Motion ratio: {}", motion.motion_ratio);
    println!("Black frame: {}", luma.is_black);
}
```

## Run tests

```bash
cargo test
cargo fmt --check
cargo clippy --all-targets --all-features -- -D warnings
```

## Current scope and limitations

- Input is supplied as decoded grayscale pixel buffers; FrameGuard does not currently decode video or fetch HLS/HTTP streams.
- Green-screen, chroma-spike, blockiness, and boundary metrics are inputs to the bitstream classifier; their extraction is not implemented in this crate yet.
- Freeze evaluation compares frames and grid zones. A time-based confirmation engine (for example, confirming a freeze over three seconds) is not included yet.
- HTTP status monitoring, scheduling, alert delivery, persistence, and root-cause analysis are outside the current SDK scope.

## Contributing

Contributions are welcome. Please open an issue to discuss substantial changes, include tests for behavioral changes, and run the formatting, test, and Clippy commands above before submitting a pull request.

See [CONTRIBUTING.md](CONTRIBUTING.md) for the contribution workflow.

## License

A license has not yet been selected. Until a license is added, the repository is publicly viewable but should not be treated as granting permission to reuse, modify, or redistribute the code.
