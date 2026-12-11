# Vice Knights

Experimental GPU runtime optimization and native DXR research.

## R4.1 validation

Hardware: NVIDIA GeForce RTX 4080 SUPER
Backend: Windows D3D12 / DXR 1.1

- 1,225 regression tests passed
- Zero regression failures
- 82 ignored tests
- 1,048,576 instanced triangles
- 1,194,393,600 verified warm ray queries
- Three outstanding GPU submissions demonstrated
- Optimized single-flight: 4.393 ms
- Optimized triple-flight: 3.761 ms
- Synthetic execution time reduction: 14.4%

These are synthetic subsystem benchmarks, not gameplay FPS.

## Roadmap

- Native hardware ray tracing validation
- GPU-driven acceleration structures
- Clustered geometry
- Trinity integration
- UniMemory integration
- Native 4K60 performance research

## Upstream

This is independent research building on existing
open-source runtime development, including ReVIctory.

Source publication is pending provenance review.
No proprietary game files are distributed.
