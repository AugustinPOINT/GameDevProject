# ADR-0001: Engine and programming languages

- **Status:** Reviewed
- **Date:** 2026-12-03
- **Deciders:** Augustin Point (solo dev)

## Context

The project is a 10-year, solo-developed open-world voxel game whose primary goals are
learning new technologies and producing a usable, playable product. The choice of engine
and languages must be future-proof (no mid-project rewrite), sustainable for one person,
and compatible with high-performance terrain generation, storage, and editing.

## Decision drivers

- Solo dev: editor tooling and iteration speed matter more than raw control.
- 10-year horizon: open-source, no licensing lock-in, stable APIs.
- Performance-critical systems (terrain generation, storage, editing, procedural placement).
- Desire to write shaders and keep growing rendering knowledge.

## Considered options

### Engine

| Option | Pros | Cons |
|---|---|---|
| **Godot 4.x** (chosen) | Open source (MIT), strong success stories, good editor, GDExtension for native code, very active | Terrain must be built ourselves; renderer less battle-tested than Unreal at scale |
| Custom C++/Vulkan engine | Maximum learning and control | 2–3 years of infrastructure before anything playable; classic solo-project killer |
| Unreal Engine | Best out-of-box rendering | Heavy, closed tooling friction, voxel support third-party, less "ours" |
| Bevy (Rust) | Whole game in Rust, great ECS | No official editor, breaking API changes between releases, pre-1.0 |

### Languages

| Option | Role | Pros | Cons |
|---|---|---|---|
| **GDScript** (chosen, game mechanics) | High-level gameplay, UI, tooling | Instant iteration, first-class in editor | Too slow for hot loops |
| **Rust via gdext** (chosen, "sensible" code) | Terrain generation, storage/editing, procedural asset placement, meshing | Memory safety over 10 years, fearless parallelism, fast, modern toolchain | Learning curve, binding API occasionally changes |
| C++ | Rejected | Familiar from the Vulkan tutorial | 10 years of solo C++ means memory bugs and build-system pain |

## Decision

1. **Engine: Godot 4.x** with the **Forward+ (Vulkan) renderer**. Chosen for its open-source
   license, active development, and good solo-dev editor experience.
2. **GDScript for main game mechanics**, UI, and editor tooling.
3. **Rust, via GDExtension (gdext), for performance-sensitive code**: terrain generation,
   terrain storage and editing, meshing, procedural asset placement. Terrain logic lives in
   an engine-independent Rust crate; the gdext layer is a thin adapter.
4. **Shaders:** written in **Godot Shading Language** (a GLSL-like language) targeting the
   Forward+ renderer. Note recorded from the author: the intent is to "code shaders in
   OpenGL"; since Godot's Forward+ renderer does not consume raw OpenGL shaders, the
   practical equivalent today is Godot Shading Language, with the option to revisit
   (custom passes, compute shaders) later.
5. **Vulkan learning remains a separate track** of the project (tutorials, small standalone
   experiments), feeding rendering knowledge into the game without tying the game to a
   custom engine.

## Consequences

- Terrain and procedural systems must be designed as engine-independent Rust crates.
- gdext binding upgrades must be tracked deliberately (Cargo.lock, migration notes in the devlog).
- Shader work starts in Godot Shading Language; the Vulkan track keeps raw-API skills alive.

## Links

- ADR-0002 (terrain algorithms), ADR-0003 (documentation/project management)
