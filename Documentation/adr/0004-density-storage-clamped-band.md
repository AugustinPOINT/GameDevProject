# ADR-0004: Density representation: clamped band, quantized bricks and octree

- **Status:** Accepted
- **Date:** 2026-12-12
- **Deciders:** Augustin Point (solo dev)

## Context

ADR-0002 decided a quantized SDF density field with an octree above brick
level, but left the exact representation open. Key open questions, resolved
here:

- A density field is dense (no zero entries), so what exactly does the octree
  compress?
- How are densities quantized, and what range do they cover?
- What can be edited or queried away from the surface?
- When must the generator re-run?

Scope note: **player terrain editing is deferred.** The terrain is
generator-based SDF (noise graphs + boolean operations) only. This ADR still
specifies the representation so that editing can be added later without a
redesign.

## Decision drivers

- Memory and disk footprint of streamed chunks in an open world.
- Deterministic regeneration is cheap (FastNoise2), so storing everything is
  rarely necessary.
- Meshing (surface nets + TransVoxel) only needs sign and near-surface values.
- Simple, debuggable structures; optimize only after profiling.

## Decision

### 1. Clamped narrow-band signed density

The generator produces a **clamped signed density band**:

```
d(x) = clamp( sdf_pipeline(x), -k, +k )    with k ≈ 2–4 voxels
```

- The generator pipeline is composed of **clamped, distance-like primitives**
  (primitives clamped to ±k before/while being combined, smooth boolean
  operations on band values). FastNoise2 displaces/warps *where the surface
  is* (e.g. domain warp before evaluating a distance); it never produces the
  stored magnitude far from the surface.
- **Clamping is not smoothing.** It saturates the magnitude far from the
  surface; the isosurface `d = 0` is bit-identical to the unclamped field.
  All noise complexity survives in where the band sits.
- **Storing raw noise output as density is explicitly rejected**: clamping a
  non-distance-like field would deform the zero level set.
- Constraint: every isolevel intended for extraction must satisfy `|c| < k`.
- Tradeoff (accepted): stored values are not true distances beyond the band.
  Metric queries (e.g. physics penetration depth) must measure against the
  surface, not read the field.

### 2. Quantization

Band values are quantized to **i8** per corner (offset encoding, 0 = surface
band center or a defined zero code; the extremes 0 and 255 correspond to the
background constants −k and +k). f16 is the fallback if profiling of future
editing shows visible accumulation artifacts. The format is part of the
versioned save format from day one.

### 3. Storage: dense bricks in the band, octree background outside

- **Surface shell** (within a few voxels of the isosurface): **dense
  quantized bricks** (i8 corners), one brick per octree leaf.
- **Uniform regions** beyond the band: collapse to single octree nodes
  holding only a **background sign**. The background constants are the
  saturation values ±k, which quantize exactly to the extreme codes; a
  uniform node stores nothing but which of the two it holds. This is the
  OpenVDB background-value idea adapted to two constants.
- The octree is a sparse index over bricks (occupancy, uniform collapse,
  dirty flags); bricks hold the corner densities. The mesher never sees the
  octree: it consumes a sampling API (corner-density lookup with a 1-voxel
  apron/ghost layer across chunk seams, cached accessor, OpenVDB-style).

### 4. Regeneration rules (generator re-runs)

The generator runs only to establish the **procedural prior**:

- Initial generation / chunk streaming.
- Load of unmodified chunks (they are not persisted; store only generator id,
  version and parameters).
- Generator/seed/noise-graph changes (affected chunks re-run).
- LOD re-derivation: a coarser LOD is the generator re-sampled at lower
  resolution (not an upsample of fine data), keeping TransVoxel seams
  crack-free and avoiding aliasing.

Never calls the generator: re-meshing after data changes (read band bricks +
neighbor aprons), raycasts/collision/gameplay queries (sign suffices away
from the surface; the band carries the rest).

### 5. Editing (deferred, design guidance for when it lands)

Editing will operate on the runtime bricks, not the compressed form:
dequantize → brush op → re-clamp to ±k → re-quantize → write back. Uniform
nodes refine to bricks seeded with the background constant. An edit never
calls the generator (the brush is itself an analytic SDF). Persistence of
edited chunks (delta records vs baked bricks) is an open decision,
deliberately postponed with editing itself. **Boundary-corners-only
persistence without the generator is rejected in advance**: a reloaded chunk
would have no interior and later edits into it would fail.

## Considered options

| Option | Verdict |
|---|---|
| **Clamped band + bricks + octree** (chosen) | Full surface fidelity, uniform regions compress to signs, editable later |
| Full dense per-chunk storage | Rejected: ~99% of corners are beyond-band saturation; pure waste |
| Store raw noise output as density | Rejected: not distance-like; clamping/quantization would deform the surface; no uniform regions |
| Boundary-corners-only persistence, no generator | Rejected: interior lost; future edits impossible (see 5) |
| Octree storing densities per corner (SVO-style) | Rejected as runtime structure: bricks + octree index are simpler and cache-friendlier; shell-octree may appear later as a serialization of edited bricks only |

## Consequences

- Storage crate stays pure Rust, no Godot dependency; sampling API is the
  only contract with the mesher.
- Unmodified chunks cost (almost) nothing on disk: generator id + params.
- Any future editing fits the representation without redesign (refine +
  write); only the persistence format remains to be decided then.
- Metrics that need true distance (physics penetration) must query the
  surface, not the stored values.
- Band width k is a tuning constant: large enough to cover extraction
  isolevels and brush radii, small enough to keep the shell thin.

## Links

- ADR-0002 (terrain data model and algorithms; generation side)
- `Bibliography/` (OpenVDB, surface nets, TransVoxel references)
