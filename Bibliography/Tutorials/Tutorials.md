# Bibliography

Curated references for GameDevProject. Add an entry with a date and one line on why it
matters. Only keep what you actually read or intend to read.

## Meshing and isosurface extraction

- Eric Lengyel, *Voxel-Based Terrain Rendering and Multi-Resolution Level Sets* — the
  TransVoxel paper (LOD seam handling). https://www.terathon.com/lengyel/voxel.pdf (checked 2026-12-03)
- TransVoxel reference implementation. https://github.com/EricLengyel/Transvoxel (checked 2026-12-03)
- Ju, Losasso, Schaefer, Warren, *Dual Contouring of Manifold Surfaces* (2002) — sharp
  features; to read before implementing DC for comparison. https://www.cs.rice.edu/~jwarren/papers/dualcontouring.pdf (checked 2026-12-03)
- 0fps (Mikola Lysenko), *Meshing in a Minecraft Game* — chunking and meshing strategy. https://0fps.net/2012/06/30/meshing-in-a-minecraft-game/ (checked 2026-12-03)
- 0fps, *Smooth Voxel Terrain (Part 2)* — surface nets vs dual contouring trade-offs. https://0fps.net/2012/07/12/smooth-voxel-terrain-storage/ (checked 2026-12-03)
- mikolalysenko/isosurface — reference JS implementations (marching cubes, surface nets). https://github.com/mikolalysenko/isosurface (checked 2026-12-03)
- Large scale smooth voxel terrain (surface nets) : https://jorisar.nl/blog/SmoothVoxelTerrain/

## Volumetric data structures (read for ideas, rejected as runtime dependency — ADR-0002)

- OpenVDB (Academy Software Foundation) — sparse volume library; steal the tree/mask ideas. https://www.openvdb.org (checked 2026-12-03)
- NVIDIA, *Accelerating OpenVDB on GPUs with NanoVDB* — GPU-friendly snapshot format. https://developer.nvidia.com/blog/accelerating-openvdb-on-gpus-with-nanovdb/ (checked 2026-12-03)

## Noise

- Auburn/FastNoise2 — SIMD noise library, Rust bindings available. https://github.com/Auburn/FastNoise2 (checked 2026-12-03)
- Terrain from noise blog : https://www.redblobgames.com/maps/terrain-from-noise/

## Rust

- The Rust Programming Language (the Book). https://doc.rust-lang.org/book/ (checked 2026-12-03)
- godot-rust (gdext) — Rust bindings for Godot 4 via GDExtension. https://github.com/godot-rust/gdext (checked 2026-12-03)
- The godot-rust Book. https://godot-rust.github.io/book/ (checked 2026-12-03)
- rayon — data-parallelism library. https://github.com/rayon-rs/rayon (checked 2026-12-03)
- What are modules. https://www.sheshbabu.com/posts/rust-module-system/

## Godot

- Godot Engine documentation. https://docs.godotengine.org (checked 2026-12-03)
- Shading language reference. https://docs.godotengine.org/en/stable/tutorials/shaders/index.html (checked 2026-12-03)

## Vulkan (separate learning track — ADR-0001)

- vulkan-tutorial.com — the tutorial currently being followed. https://vulkan-tutorial.com (checked 2026-12-03)
- vkguide.dev — second pass, more practical/engine-oriented. https://vkguide.dev (checked 2026-12-03)

## SDF and rendering

- Inigo Quilez, *Distance Functions* — SDF primitives and operators. https://www.iquilezles.org/www/articles/distfunctions/distfunctions.htm (checked 2026-12-03)
- Keen Games, *Creating the world of Enshrouded* — production voxel+SDF terrain talk. https://youtu.be/G6wXwZQISVY (checked 2026-12-03)

## Tooling

- Tracy Profiler — frame profiling (integrated in Godot 4.6+). https://github.com/wolfpld/tracy (checked 2026-12-03)

## Communities

- r/VoxelGameDev. https://www.reddit.com/r/VoxelGameDev/ (checked 2026-12-03)
