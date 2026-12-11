# Vice Knights changelog

## R4.6.0.1 • December 11, 2026

- Added native resolution and frame limit buttons to the cinematic launcher. Keyboard shortcuts are R for resolution and F for frame limit.
- Preserved the selected profile across the launcher handoff and removed conflicting saved scaling, pacing and frame generation options for the current launch.
- Applied the local NVIDIA SDK check to both native profiles. Adjusted the launcher's low-memory warning for 1440p and 4K.
- Added an opt-in timed Play mode for isolated diagnostic runs. Added regression tests for invalid profiles, input handling and all six supported combinations.
- Included an RTX 4080 SUPER configuration example and documented the native CPU build settings, city timings and remaining rendering limits.
- Retained the original engine, authentication, game data and preload paths. This release contains only a source delta, configuration example, documentation and license.
