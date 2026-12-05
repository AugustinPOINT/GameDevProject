# GameDevProject — Devlog

**Author:** Augustin Point
**Project:** Open-world voxel game (personal 10-year project)
**Start date:** 2026-12-03
**Update cadence:** one entry per week (short) + one entry per milestone (detailed)

Entry template:

```
## Entry NNN — YYYY-MM-DD — Title
### Status          (project health, one line)
### What I did
### What I learned  (the durable stuff; distill into Knowledge later)
### Decisions       (link ADRs if any)
### Problems / open questions
### Next steps
```

---

## Entry 000 — 2026-12-03 — Project kickoff: first decisions

### Status

Planning phase complete. No repository code yet. Decisions recorded, and roadmap generated.

### Where I'm starting from

- Vulkan tutorial in C++ (rendering pipeline understood up to the basics; shaders not written yet).
- Marching cubes and surface nets implemented in Unity; read about dual contouring.
- Triplanar shader written in Unity for the marching cubes output.
- Light deep-learning background (theory only, a few years out of date).
- Strong parallel/distributed systems background (PhD work), useful for chunk streaming and meshing parallelism.

### What I did

- Defined the project goal: a small, polished open-world voxel game (few km², 2–3 biomes) with
  player terrain editing, roads, creature AI, and a distinct art style — not an Enshrouded-scale world.
- Reviewed and selected technologies (see ADRs below).
- Decided against OpenVDB/NanoVDB as runtime storage; kept as optional interchange format.
- Set up documentation structure: devlog, ADRs, bibliography, roadmap.

### Decisions

- [ADR-0001](docs/adr/0001-engine-and-languages.md) — Engine and languages:
  Godot 4.x (Forward+/Vulkan), GDScript for game mechanics, Rust via gdext for
  performance-critical systems, Godot Shading Language for shaders, Vulkan as a separate learning track.
- [ADR-0002](docs/adr/0002-terrain-data-and-algorithms.md) — Terrain data and algorithms:
  SDF terrain, octree weight storage, custom sparse storage (no OpenVDB), surface nets first
  in an engine-independent Rust crate, dual contouring later for comparison, TransVoxel for
  LOD seams, rayon for chunk streaming, FastNoise2 for procedural SDF generation.
- [ADR-0003](docs/adr/0003-documentation-and-project-management.md) — Documentation and
  project management: devlog + ADRs + roadmap in Markdown in the repo, Personal Knowledge
  in Vibe (one file per topic, backed up locally), git with disciplined commits/tags,
  Bibliography folder.

### What I learned

- Writing the ADRs forced precision: "use OpenGL for shaders" vs "Godot Forward+ renderer"
  are incompatible statements, and resolving that tension is exactly what ADRs are for.

### Problems / open questions

- Roadmap not yet written (planned next session, based on the phased 10-year plan).
- Rust learning curve is the main short-term risk; mitigation: learn Rust in parallel with
  porting the existing Unity marching-cubes work into a small Rust crate.

### Next steps

1. Initialize the git repository and push a first commit with this documentation.
2. Generate `roadmap.md` (phased plan).
3. Set up a Rust workspace with a `terrain-core` crate; port surface nets from Unity with unit tests.
4. Continue the Vulkan tutorial as the separate learning track.
