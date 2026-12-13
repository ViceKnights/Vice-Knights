# Vice Knights renderer experiment · 2026-12-13

This incremental source patch targets a matching local 4.9.0.6 renderer layout. The public repository alone cannot build it. No game files, cache, personal media or runnable build are included.

## Try it

From a clean matching source tree run `git apply --check path/to/root-delta-4906.patch`, then `git apply path/to/root-delta-4906.patch`. Use the [existing build instructions](./README.md). Set `VICTORY_ROOT_DELTA=1` for the experiment or `0` for the control. Compare VK_ROOT requested and sent words. Keep resolution, checkpoint, cache state and other switches identical.

The patch tracks graphics and compute root constants separately and sends only the span containing changed words. The private trial also used existing GPU detiling and deferred residency switches. These are independent of the patch. Keep them fixed during comparisons.

Build the optional CSV reader with `rustc --edition 2021 -O frame_lows.rs`. Pass the presentation CSV as the first argument. Loading and cinematics count unless excluded before analysis.

## Evidence and limitations

The private build passed 18 filtered tests including root replay and boundary checks. The frame-time unit test passed separately. The exported patch was rebased to remove private instrumentation dependencies and passed apply and reverse checks on the local verification source. A full build of this rebased patch remains unverified.

A mixed 4K-menu diagnostic run showed a median of 4.6 ms waiting for descriptor checks across 143 reporting windows with at least 100 title command lists per frame. GPU list timing is delayed. Overlapping CPU and GPU times cannot be added. No controlled FPS gain or native 4K60 result is established.

Derived in part from [VODKA](https://github.com/skuza-oss/vodka/tree/ad61e45734ef790fe2de3f16e425eb566e48fc2d), GPL-3.0-or-later. See source headers for attribution.
