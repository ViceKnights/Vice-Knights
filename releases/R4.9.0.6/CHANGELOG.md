# Vice Knights 4.9.0.6

December 12, 2026 · Experimental source update for a matching R4.6 launcher tree

- Check a saved Direct3D pipeline library and a sample of translated shaders before repeating a full launcher preload. Preserve the manual repair path.
- Add a 4,096 MiB resident archive option, a reserve for small reads and runtime counters. This is a system RAM ceiling.
- Handle converged lane masks in a single 32-thread compute group on a 32-lane host. The shadow compute test now creates a D3D12 pipeline. Geometry-stage conversion remains open for 195 inputs.
- Draw a gradient VI after the wordmark and support both three-scene and five-scene launcher reels. Media stays local.

The experimental build does not establish 60 FPS gameplay. No game files, binaries, personal media, saves or caches are distributed.
