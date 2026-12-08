# GameDevProject — Roadmap

**Version:** 1.0 — 2026-12-03
**Owner:** Augustin Point
**Related docs:** `devlog.md`, `docs/adr/` (ADR-0001 to ADR-0003)

## Assumptions this plan is built on

- **Time budget: under 5 h/week** (~200-250 h/year, ~2,000-2,500 h over 10 years).
  All durations below assume this. If life allows more, phases compress; if less, cut
  scope per the adjustment policy, never the rituals.
- Solo developer, documentation-first, English docs.
- Decisions fixed in ADRs: Godot 4.x Forward+, GDScript mechanics, Rust/gdext core,
  SDF terrain + octree, surface nets first, TransVoxel, rayon, FastNoise2, no OpenVDB.

## Operating rules (the part that must never slip)

- **Weekly:** one short devlog entry, even for "nothing done" weeks. 10 minutes.
- **Each milestone:** playable build, git tag `milestone/NNNN-name`, Personal Knowledge
  backup to local disk, devlog milestone entry.
- **Quarterly (15 min):** review this roadmap, adjust dates, note slippage.
- **Adjustment policy:** if a phase slips, cut that phase's scope. Never extend the
  phase silently, never drop the rituals. The 10-year horizon can stretch; the weekly
  cadence cannot.
- **Every system must serve a playable loop.** No standalone tech demos that don't end
  up in the game.

## Phase overview

| Phase | Period | Goal | Exit milestone |
|---|---|---|---|
| 0 — Foundations | Dec 2026 → Jun 2027 | Rust + docs in place, surface nets ported | Chunk generated and meshed from the CLI, tests green |
| 1 — Walkable terrain | Jun 2027 → Dec 2028 | Terrain in Godot, stylized art direction decided | Walk infinitely over hills at 60 fps |
| 2 — Persistent editable world | 2029 → mid-2030 | Editing, LOD, textures, roads, placement | Dig, build, save, reload: no holes at any LOD |
| 3 — Character and creatures | Mid-2030 → end 2032 | Player, animations, creature AI, vertical terrain | 15-minute vertical slice with a playable loop |
| 4 — Content and advanced tech | 2033 → mid-2034 | Art content, SDF optimization study, DL side-track | Content-complete small world, perf targets met |
| 5 — Ship and iterate | Mid-2034 → 2036 | Release small, iterate | Published build (itch.io/Steam), year of iteration |

## Phase details

### Phase 0 — Foundations (Dec 2026 → Jun 2027, ~150 h)

**Goal:** repository, tooling, and first Rust code. No engine yet.

- Initialize git repo with the documentation structure (already drafted); first commit, first tag.
- Learn Rust (the Book) in parallel with porting the Unity marching cubes/surface nets work.
- Create the `terrain-core` crate: SDF chunk type, FastNoise2 generation, surface nets
  meshing, all as pure tested functions, rendering to `.obj` from a CLI.
- Continue the Vulkan tutorial as the separate learning track.
- **Decide the stylized art direction** (reference images, palette, one mood board) —
  recorded as an ADR so content work in later phases has a target.

*Exit:* `milestone/0001-terrain-core-cli` — generate and mesh a chunk from the command line, unit tests green.

### Phase 1 — Walkable terrain (Jun 2027 → Dec 2028, ~350 h)

**Goal:** the same terrain, running in Godot, streamed and walkable.

- Godot project + gdext adapter over `terrain-core`.
- Chunk streaming with a frame-budgeted job queue (rayon), frustum/distance prioritization.
- Simple collision on the meshed terrain.
- Triplanar material in Godot Shading Language (port of the Unity one), greedy meshing.
- First profiling setup (Tracy) and first frame-time budget: this habit starts now.

*Learning goals covered:* procedural generation, chunk management, parallelization, shaders.

*Exit:* `milestone/0002-walkable-infinite-terrain` — walk infinitely over hills at 60 fps on the target machine.

### Phase 2 — Persistent editable world (2029 → mid-2030, ~400 h)

**Goal:** the world becomes a place you can modify and keep.

- Octree LOD above the brick level, halving resolution per distance level.
- TransVoxel seams between LOD levels (no cracks — expect this to be the hardest task so far).
- Player terrain editing: dig/build tools, dirty-chunk remeshing, **versioned save format from day one**.
- Multiple texture blending: texture arrays + splat maps.
- Roads: splines carved into the SDF.
- Asset placement: Poisson-disk sampling with biome rules (grass, rocks, trees).

*Learning goals covered:* terrain editing, storage, multiple texture blending, road generation, auto LOD.

*Exit:* `milestone/0003-editable-persistent-world` — dig a tunnel, build a hill, save, reload, still correct at every LOD.

### Phase 3 — Character and creatures (mid-2030 → end 2032, ~500 h)

**Goal:** a game instead of a tech demo.

- Third-person character controller; one rigged character, a few animations (AnimationTree).
- 2-3 creature types: behavior trees / state machines, steering, simple senses.
- Vertical terrain: caves, cliffs, simple structures.
- First **vertical slice**: a 15-minute loop — explore, encounter, interact, terrain change.
- Placeholder art is fine here; playtest the loop and write down what's fun.

*Learning goals covered:* AI creatures, character animation basics, game design fundamentals.

*Exit:* `milestone/0004-vertical-slice` — a stranger can play 15 minutes and want to continue.

### Phase 4 — Content and advanced tech (2033 → mid-2034, ~300 h)

**Goal:** make the slice beautiful and fast, and feed curiosity with side-tracks.

- Blender modeling of the stylized asset set; character customization limited to
  skeleton + swappable meshes.
- Particle shaders, biome variety (target: 2-3 biomes, no more).
- SDF optimization study (Enshrouded-style techniques): implement only what profiling
  and a prototype justify (e.g. SDF-based effects, compute meshing if the CPU is the bottleneck).
- **Deep learning side-track** (optional, sandboxed, never blocking): ML-assisted asset
  placement or creature behavior experiments; each gets an ADR only if it ships into the game.

*Learning goals covered:* 3D modeling, texture creation, SDF rendering optimization, particle shaders, optional ML.

*Exit:* `milestone/0005-content-complete` — content-complete small world at performance targets.

### Phase 5 — Ship and iterate (mid-2034 → 2036, ~400 h)

**Goal:** a released game and a year of polishing it.

- Polish, audio, menus, settings, export to Windows/Linux.
- Release small and early (itch.io first), gather feedback, iterate.
- Cut anything that isn't the proven vertical-slice loop.

*Exit:* published build; then the 10th year is iteration on a shipped game, not first release.

## Explicitly not in the plan

- Multiplayer / networking — never.
- Custom engine or replacing Godot's renderer wholesale.
- OpenVDB as runtime storage (ADR-0002); GPU compute meshing before profiling demands it.
- Deep learning in the main track (side-track only, from Phase 4).
- Full character customization, realistic art, photorealism.
- Procedural animation, water simulation, weather systems, mod support.
- A second game, engine-side side-projects, or tutorial-writing during phases 1-3.

## Known hard parts (budget extra skepticism here)

1. **TransVoxel + octree LOD** — the single most likely source of lost months. Do it
   last in Phase 2, behind a feature flag, with the flat-LOD fallback always working.
2. **Editing + persistence + save versioning** — design the format before writing tools,
   and test round-trips from day one.
3. **The Phase 2→3 transition** — tech people (you included) stall here; the cure is
   playing the game weekly and writing down what's fun.
4. **Content volume in Phase 4** — 2-3 biomes is already a lot of Blender hours; resist
   the fifth biome.

## Version history

- 1.0 — 2026-12-03 — Initial roadmap, re-baselined for a <5 h/week budget.


## Alternative steps:
**Steps**: Here are the main steps to achieve the Phase 0 objectives.

----------------------------------- Phase 0 --------------------------------------
1) Setup the project with the working gdextension setup.
2) Implement in the `terrain-core` crate the surfacenets algorithm. Have a simple data storage solution (1 chunk to start), and use basic hardcoded isosurface functions.
3) Add a chunk management system to load / unload parts of the terrain.
4) Optimize the data storage using octrees and data compression (see OpenVDB).
5) Start playing with fastnoise2 to create interesting "walkable" first worlds. Use the c++ library inside rust to create the node trees with code.
6) Add basic shaders (triplanar)
----------------------------------- Phase 1 --------------------------------------
7) Optimization: profiling, parallelizing with rayon, LOD system ...
8) Start organizing terrain preprocessing operations into passes. Ex: Pass0: convert world to SDF, Pass1: Erosion, Pass2: roads, Pass3: Procedural assets, Pass4: Constructive Shape Geometry, ...
9) Convert world to SDF to perform CSG operations and terrain editing
10) Add erosion
11) 