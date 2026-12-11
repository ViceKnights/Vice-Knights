# Changelog

## R4.2 - 2026-12-11 (validated)
- Added a dynamic translated-scene diagnostic with changing vertex positions and instance transforms.
- Exercised BLAS rebuild and refit in both debug and optimized modes: 48 warm epochs, 398,131,200 ray results, zero fallbacks.
- Optimized mean GPU AS time: 0.261813 to 0.144752 ms (44.71% lower); median host time 5.511750 to 5.480250 ms (0.57% lower).
- Production compile check and full diagnostic regression passed: 1,225 passed, 0 failed, 83 ignored.
- Includes incremental source patch and sanitized benchmark CSV. No production scheduling changes.

## R4.1 - 2026-12-11 (validated)
- Added warm multi-flight synthetic benchmark with independent output and timestamp slots.
- Verified 72 warm dispatches in each of debug and optimized builds; 1,194,393,600 ray results combined.
- Optimized median of round averages: 4.392692 ms at depth 1, 3.760833 ms at depth 3 (14.38% lower, excluding CPU verification).
- Production configuration compile check and default diagnostic regression passed: 1,225 passed, 0 failed, 82 ignored.

## R4.0.1 / R4.0
- Added warm synchronous and split-sender scene reuse tests.
- Recovered optimized diagnostic compilation using opt-level 2, LTO disabled and 16 codegen units.
- Verified 24 warm dispatches and 199,065,600 ray results across both paths.
- Regression: 1,225 passed, 0 failed, 81 ignored.

## R3.9
- Added a synthetic 4K scene using 16,384 unique triangles and 64 translated instances (1,048,576 instanced triangles).
- Verified 8,294,400 ray queries per cold dispatch with exact hit/miss classification.

## R3.8 / R3.7
- Validated translated indexed geometry, instance transforms and masks.
- Added synthetic 4K native ray-query grid.

## R3.6 / R3.5 / R3.4
- Added diagnostic tracking across split, deferred and synchronous submission paths, with fence and retirement assertions.

## R3.3 / R3.2 / R3.1
- Native inline ray queries, native BLAS/TLAS postbuild diagnostics, and bootstrap/fence correctness checks.

All reported performance measurements are synthetic subsystem results, not gameplay FPS.
