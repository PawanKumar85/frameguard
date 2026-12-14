# FrameGuard v0.1.0 — MVP Scope

## Current Project Goal

Build a reliable, modular core video-quality detection engine in Rust. The immediate priority is detection correctness, temporal reasoning, input safety, and automated validation—not service integrations or machine-learning classification.

FrameGuard should provide reusable video-analysis primitives and detectors that other applications can embed.

## v0.1.0 Objectives

- Establish a validated and tested baseline for the existing MAE, SSIM, and luma metrics.
- Add strict frame-buffer and dimension validation.
- Introduce a Temporal Analysis Engine to evaluate metrics across consecutive frames.
- Implement freeze-frame detection with configurable thresholds and confirmation duration.
- Implement black-screen detection with configurable luma thresholds and duration.
- Add automated unit and integration tests.
- Add reproducible benchmarks for throughput, latency, and memory usage.

## Recommended Implementation Order

### P0 — Stabilize Existing Core

- [ ] Audit MAE, SSIM, luma, and bitstream implementations.
- [ ] Validate frame dimensions, stride, buffer length, and supported pixel formats.
- [ ] Define behavior for empty frames, invalid dimensions, and invalid regions of interest (ROIs).
- [ ] Add unit tests for normal, boundary, and invalid inputs.
- [ ] Preserve scalar implementations as the correctness baseline.

### P1 — Temporal Analysis and First Detectors

- [ ] Define temporal frame/metric data structures.
- [ ] Define a configurable temporal window and timestamp handling.
- [ ] Implement temporal metric aggregation and detector state transitions.
- [ ] Implement freeze detection using consecutive-frame evidence and a confirmation duration.
- [ ] Support ROI-based freeze analysis so moving regions, such as news tickers, do not hide a frozen main picture.
- [ ] Implement black-screen detection using luma statistics and configurable thresholds.
- [ ] Add integration tests for temporal sequences and false-positive cases.

### P2 — Measure and Optimize

- [ ] Establish baseline benchmarks before optimization.
- [ ] Add SIMD implementations for suitable pixel-level operations.
- [ ] Compare optimized outputs against scalar reference outputs.
- [ ] Add parallel processing only where benchmarks show a benefit.
- [ ] Measure throughput, latency, and memory usage across representative frame sizes.

## Temporal Analysis Engine — First Design Target

The Temporal Analysis Engine is the recommended first feature after stabilizing the existing primitives.

Its responsibility is to maintain and evaluate time-ordered frame metrics. It should provide shared temporal evidence to detectors rather than embedding freeze-specific rules inside MAE or SSIM.

Initial design requirements:

- Accept frame metrics with timestamps or sequence identifiers.
- Maintain a bounded history/window.
- Handle missing, duplicated, and out-of-order samples explicitly.
- Expose configurable thresholds and confirmation windows.
- Keep detector state transitions deterministic and testable.
- Avoid retaining full frame buffers when metric history is sufficient.

## Out of Scope for v0.1.0

The following are not part of the first MVP:

- HLS monitoring, HTTP polling, alert delivery, and dashboard services.
- Audio analysis and audio/video synchronization.
- Python and Node.js bindings.
- GPU acceleration.
- ML-based anomaly classification.
- Distributed processing and cloud orchestration.

These may be considered after the core library has stable APIs, correctness tests, and benchmark evidence.

## Acceptance Criteria

The v0.1.0 milestone is ready when:

- Invalid frame inputs are rejected safely and consistently.
- Existing metric implementations have unit-test coverage for normal and boundary cases.
- Temporal processing is deterministic for a given ordered input sequence and configuration.
- Freeze and black-screen detectors support configurable thresholds and confirmation durations.
- ROI behavior is covered by tests.
- Scalar and optimized implementations, where both exist, produce equivalent results within documented tolerances.
- Benchmarks can be run reproducibly and their methodology is documented.

## Engineering Principles

- Keep low-level metrics independent from higher-level detectors.
- Keep temporal analysis separate from individual detector policies.
- Prefer explicit configuration over hard-coded thresholds.
- Preserve a scalar reference implementation.
- Optimize only after correctness tests and baseline benchmarks exist.
- Keep the core library independent of network, database, and UI concerns.
