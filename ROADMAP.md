# FrameGuard – Development Roadmap

This roadmap describes the planned evolution of FrameGuard as a modular, high-performance video quality analysis engine.

## Phase 1: Core Detection

- [ ] Freeze frame detection
  - Analyze consecutive frames over time.
  - Support configurable confirmation duration and thresholds.
  - Support region-of-interest (ROI) analysis to avoid moving tickers masking a freeze.
- [ ] Black screen detection
  - Detect full-frame and partial black regions.
  - Use luma statistics and configurable thresholds.
  - Reduce false positives on legitimate dark scenes.
- [ ] Green screen and color anomaly detection
  - Analyze RGB and YCbCr channel distributions.
  - Detect abnormal color dominance and sudden color shifts.
- [ ] Scene change detection
  - Detect abrupt transitions between scenes.
  - Avoid interpreting legitimate scene changes as freezes.
- [ ] Temporal analysis engine
  - Evaluate metrics across consecutive frames.
  - Provide shared temporal signals for freeze, duplicate-frame, and glitch detection.

## Phase 2: Performance Optimization

- [ ] SIMD optimization for pixel-level operations.
- [ ] Rayon-based parallel processing where workloads can be safely partitioned.
- [ ] Zero-copy frame processing where ownership and buffer lifetimes permit.
- [ ] Reusable frame buffers and memory pooling.
- [ ] Benchmark suite for throughput, latency, and memory usage.

## Phase 3: Intelligence and Integrations

- [ ] ML-based anomaly classification as an optional extension.
- [ ] Python bindings.
- [ ] Node.js bindings.
- [ ] Command-line interface (CLI) for local analysis.
- [ ] Structured JSON detection reports.
- [ ] Custom detector/plugin architecture.

## Engineering Principles

- Keep metric implementations (MAE, SSIM, luma, and related primitives) independent from higher-level detectors.
- Keep detectors modular and composable.
- Preserve a scalar implementation as a correctness baseline and fallback for optimized paths.
- Validate optimized implementations against scalar results.
- Make thresholds and confirmation windows configurable rather than hard-coded.
- Include correctness tests and benchmark evidence with performance-related changes.

## Contribution Guidance

Contributors can help by implementing roadmap items, improving detection accuracy, optimizing performance, adding tests and benchmarks, and improving documentation. For substantial changes, open an issue first to discuss the design before submitting a pull request.
