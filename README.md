# GameDevProject
GameDevProject is a long term project for the solo development of a 3D voxel game. Rather of a commercial project, it is more of a educative project. The goal is to learn programming tools, algorithms and technologies, as well as practice different artistic mediums including shaders, textures, procedural worlds, character animations ...

## Building
The project uses the godot-rust library to allow to program in rust. The rust workspace hence needs to be compiled before using godot.
To generate the rust libraries and binaries, go inside the `Rust/` directory and run
```bash
cargo build
```
A `target/` directory should be created under the `Rust/` directory, containing the compiled libraries and binaries.