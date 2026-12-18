# ADR-0002: Terrain data model and algorithms

- **Status:** Reviewed
- **Date:** 2026-12-03
- **Deciders:** Augustin Point (solo dev)

## Context

The core of the project is a procedurally generated, player-editable voxel terrain with
overhangs and caves, streamed in an open world with multiple LOD levels. Storage, editing,
meshing, and parallelism choices made here affect every later system.

## Decision drivers

- Player editing (dig, build) with persistence and save-format versioning.
- Chunk streaming with LOD; no cracks between LOD levels.
- Solo dev: prefer simple, debuggable, testable implementations; optimize only after profiling.
- Learning goal: understand sparse volumetric data structures hands-on.

## Considered options

### Terrain representation

- **SDF (signed distance field) density field** (chosen): supports overhangs, caves,
  cheap geometry queries, and matches the approach of production voxel games
  (e.g. Enshrouded's voxel structure accelerated by SDFs).
- Heightmap: simpler but rules out overhangs and caves.

### Volumetric storage library

| Option | Verdict |
|---|---|
| **Custom sparse storage in Rust** (chosen) | Full control over edit patterns, dirty tracking, save format; a core learning goal |
| OpenVDB | Rejected: Rust bindings are unmaintained placeholders; library is VFX-oriented (out-of-core simulation, Houdini/Blender interchange), heavyweight (Boost/TBB), and does not fit interactive player-edit patterns |
| NanoVDB | Kept as optional *interchange/read* path only (pure-Rust reader available); read-only at runtime, not an editing structure |

### Meshing algorithm

| Option | Verdict |
|---|---|
| **Surface nets first** (chosen) | Simple, robust, ~95% of dual contouring's visual result on smooth terrain |
| Dual contouring later | Implement eventually, in the same engine-independent crate, to compare output (triangle counts, meshing speed, visual quality) before adopting |
| Marching cubes | Known from Unity work; superseded by surface nets for smooth terrain |

### Other algorithms

- **TransVoxel** (Lengyel) for crack-free transitions between chunk LOD levels: adopted.
- **rayon** (Rust) for CPU-parallel chunk generation and meshing during streaming: adopted
  (start on CPU; move meshing to GPU compute only if profiling proves it necessary).
- **FastNoise2** for procedural SDF generation (Rust-compatible bindings available): adopted.

## Decision

1. Terrain is stored as a **quantized SDF density field** (i8/f16 bricks), with an
   **octree** for weight/density storage above the brick level.
2. **Custom sparse brick storage in Rust**, inspired by OpenVDB ideas (dense 32³ or 16³
   bricks, value masks for uniform regions, dirty flags, accessor cache). ADR-0002 is
   deliberate: no OpenVDB at runtime; `.vdb`/`.nvdb` may be supported as an import format
   for hand-sculpted content.
3. **Surface nets** implemented first, inside an **engine-independent Rust crate**, with
   unit tests. **Dual contouring** may be implemented later purely for comparison
   (triangles, speed, visuals); adoption requires measured benefit.
4. **TransVoxel** handles LOD borders between chunks.
5. **rayon** parallelizes chunk streaming (generation + meshing) across cores.
6. **FastNoise2** generates the procedural SDF.
7. Player edits remesh only dirty chunks; the save format is versioned from day one.
8. **Coordinate convention (Godot-style, right-handed):** `x` = right, `y` = up,
   `-z` = forward. Applies to the whole terrain pipeline (SDF sampling, density
   storage, meshing). Voxel corner numbering in the meshing crate follows
   `i = dx | dy << 1 | dz << 2` (bit 0 = x, bit 1 = y, bit 2 = z); the mesher's
   lookup tables and triangle winding must all be generated from this single
   convention.

## Consequences

- The meshing/storage crate must have no Godot dependency (pure functions:
  `(SDF brick data) -> (vertices, indices)`), enabling tests, benchmarks, and a later GPU port.
- GPU compute meshing is explicitly deferred until profiling justifies it.
- A bibliography of the underlying papers/tutorials is maintained in `Bibliography/`.

## Links

- ADR-0001 (languages), ADR-0003 (documentation); `Bibliography/README.md`
- ADR-0004 (density representation: clamped band, quantization, bricks +
  octree details; supersedes the storage details of Decision items 1–2 here)
