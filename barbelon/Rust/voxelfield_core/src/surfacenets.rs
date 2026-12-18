/*
Surface Nets meshing for terrain chunks, engine-independent.

Pipeline (see ADR-0002):
  0. densities: owned by the `densities` module (generated or loaded).
  1. generate_vertices: one vertex per boundary voxel, position = average of
     the surface crossings on the crossed edges (1 single pass).
  2. generate_triangles: quads (2 triangles) between neighboring boundary
     voxels, using a 2-slice rolling buffer on z.

Conventions (ADR-0002, Godot-style right-handed):
  - Axes: x = right, y = up, -z = forward.
  - SDF sign convention: negative density = inside, surface at density = level.
  - Corner numbering: `i = dx | dy << 1 | dz << 2` (bit 0 = x, bit 1 = y, bit 2 = z).
  - Edge numbering: edge e is the pair (CUBE_EDGES[2e], CUBE_EDGES[2e+1]).
    Edges 0, 1, 2 are the three edges from corner 0 along +x, +y, +z; the
    triangle pass uses their bits to emit quads in the negative x, y, z
    directions.
  - All lookup tables are derived from this single convention via `const fn`
    (evaluated at compile time, zero init cost).
*/

use crate::densities::Densities;

//-------------------------------|| LOOKUP TABLES ||--------------------------------//

/// The 12 edges of a voxel as pairs of corner indices (24 entries).
const CUBE_EDGES: [u8; 24] = compute_cube_edges();

/// For each of the 256 corner inside/outside configurations, a bit mask of the
/// 12 edges crossed by the surface (bit e set = edge e is crossed).
const CROSSED_EDGES: [u16; 256] = compute_crossed_edges();

/// Enumerates each edge once as `(i, i ^ bit)` pairs, i in 0..8, bit in {1,2,4}.
///
/// Generation order guarantees the first three edges are (0,1), (0,2), (0,4):
/// the three negative-corner edges along +x, +y, +z.
const fn compute_cube_edges() -> [u8; 24] {
    let mut edges = [0u8; 24];
    let mut k = 0;
    let mut i = 0;
    while i < 8 {
        let mut bit = 1;
        while bit <= 4 {
            let p = i ^ bit;
            if i <= p {
                edges[k] = i as u8;
                edges[k + 1] = p as u8;
                k += 2;
            }
            bit <<= 1;
        }
        i += 1;
    }
    edges
}

/// An edge is crossed when its two corners are on opposite sides of the level.
const fn compute_crossed_edges() -> [u16; 256] {
    let mut table = [0u16; 256];
    let mut k = 0;
    while k < 256 {
        let mut mask = 0u16;
        let mut e = 0;
        while e < 12 {
            let inside_a = k & (1 << CUBE_EDGES[2 * e]) != 0;
            let inside_b = k & (1 << CUBE_EDGES[2 * e + 1]) != 0;
            if inside_a != inside_b {
                mask |= 1 << e;
            }
            e += 1;
        }
        table[k] = mask;
        k += 1;
    }
    table
}


//-------------------------------|| PUBLIC MeshScratch ||--------------------------------//

/// Scratch buffers reused across chunks: cleared only reallocated when a chunk is bigger than any previous one.
pub struct MeshScratch {
    /// Compacted vertex positions, chunk-local coordinates, in scan order.
    pub vertices: Vec<[f32; 3]>,
    /// Triangle indices into `vertices`, 3 per triangle.
    pub indices: Vec<u32>,
    /// 2-slice rolling buffer: vertex index per voxel for z slices z and z-1,
    /// u32::MAX = no vertex. Layout: [slice z][x + y*nx], then [slice z-1].
    buffer: Vec<u32>,
}

impl MeshScratch {
    pub fn new() -> Self {
        Self { vertices: Vec::new(), indices: Vec::new(), buffer: Vec::new() }
    }
}


//-------------------------------|| PUBLIC MeshParams ||--------------------------------//

/// Per-chunk parameters (voxel counts come from the density grid).
pub struct MeshParams {
    /// Size of one voxel along each axis, chunk-local units.
    pub voxel_size: [f32; 3],
}


//-------------------------------|| PUBLIC SurfaceNets ||--------------------------------//

/// Static meshing parameters.
pub struct SurfaceNets {
    /// Density value separating inside (< level) from outside (>= level).
    surface_level: f32,
}

/// Sentinel stored in `MeshScratch::buffer` for voxels without a vertex.
const NO_VERTEX: u32 = u32::MAX;

impl SurfaceNets {
    pub fn new(surface_level: f32) -> Self {
        Self { surface_level }
    }

    /// Runs the full pipeline on one chunk's density grid.
    pub fn compute_mesh(
        &self,
        scratch: &mut MeshScratch,
        densities: &Densities,
        params: &MeshParams,
    ) {
        let [sx, sy, sz] = densities.dims();
        // Voxel counts: one less than sample counts per axis.
        let [nx, ny, nz] = [sx - 1, sy - 1, sz - 1];

        scratch.vertices.clear();
        scratch.indices.clear();
        scratch.buffer.clear();
        scratch.buffer.resize(2 * nx * ny, NO_VERTEX);

        self.generate_vertices(scratch, densities, params, [nx, ny, nz]);
        self.generate_triangles(scratch, densities, [nx, ny, nz]);
    }

    //-----------------------------|| PASS 1: VERTICES ||--------------------------//

    /// Emits one vertex per boundary voxel (8 corners not all inside, not all
    /// outside). Vertices are compacted in scan order (x inner, then y, then z);
    /// the triangle pass relies on this ordering to regenerate their indices.
    fn generate_vertices(
        &self,
        scratch: &mut MeshScratch,
        densities: &Densities,
        params: &MeshParams,
        dims: [usize; 3], // voxel counts
    ) {
        let [nx, ny, nz] = dims;

        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    let mut corners = [0.0f32; 8];
                    densities.densities_at(x, y, z, &mut corners);

                    let flags: u8 = corner_flags(&corners, self.surface_level);
                    if !is_boundary(flags) {
                        continue;
                    }

                    // Base position of the voxel's negative corner, in chunk-local coordinates.
                    let base = [
                        x as f32 * params.voxel_size[0],
                        y as f32 * params.voxel_size[1],
                        z as f32 * params.voxel_size[2],
                    ];

                    scratch.vertices.push(voxel_vertex(&corners, flags, self.surface_level, base, params.voxel_size));
                }
            }
        }
    }

    //-----------------------------|| PASS 2: TRIANGLES ||-------------------------//

    /// Re-walks the voxels in the same scan order, re-deriving each boundary
    /// voxel's vertex index (scan order = emission order of pass 1), then emits
    /// one quad per negative-direction crossed edge.
    fn generate_triangles(
        &self,
        scratch: &mut MeshScratch,
        densities: &Densities,
        dims: [usize; 3], // voxel counts
    ) {
        let [nx, ny, nz] = dims;
        let slice_len = nx * ny;

        let mut next_vertex = 0u32;
        for z in 0..nz {
            // Offsets of the current and previous z slices in the flat buffer.
            let cur_off = (z & 1) * slice_len;
            let prev_off = cur_off ^ slice_len;

            for y in 0..ny {
                for x in 0..nx {
                    let mut corners = [0.0f32; 8];
                    densities.densities_at(x, y, z, &mut corners);

                    let flags = corner_flags(&corners, self.surface_level);
                    // Skip non-boundary voxels
                    if !is_boundary(flags) {
                        continue;
                    }

                    // This boundary voxel owns the next vertex index.
                    let here = cur_off + x + y * nx;
                    let there = prev_off + x + y * nx;
                    scratch.buffer[here] = next_vertex;
                    next_vertex += 1;

                    let crossed = CROSSED_EDGES[flags as usize];
                    for d in 0..3 {
                        // Skip non-crossed edges (of the first 3)
                        if crossed & (1 << d) == 0 {
                            continue;
                        }

                        // Quad spanned by the two axes other than d; it
                        // connects this voxel's vertex with the neighbors at
                        // -1 along those axes (u, v), and at -1 along both.
                        // z-neighbors live in the previous slice.
                        let (u_idx, v_idx, uv_idx) = match d {
                            // x edge: quad in the y,z plane.
                            0 => {
                                if y == 0 || z == 0 {
                                    continue;
                                }
                                (
                                    here - nx,      // y - 1
                                    there,          // z - 1
                                    there - nx,     // y - 1, z - 1
                                )
                            }
                            // y edge: quad in the x,z plane.
                            1 => {
                                if x == 0 || z == 0 {
                                    continue;
                                }
                                (
                                    there,          // z - 1
                                    here - 1,       // x - 1
                                    there -1,       // x - 1, z - 1
                                )
                            }
                            // z edge: quad in the x,y plane.
                            _ => {
                                if x == 0 || y == 0 {
                                    continue;
                                }
                                (
                                    here - 1,       // x - 1
                                    here - nx,      // y - 1
                                    here - nx - 1,  // x - 1, y - 1
                                )
                            }
                        };

                        let b = scratch.buffer[here];
                        let du = scratch.buffer[u_idx];
                        let dv = scratch.buffer[v_idx];
                        let duv = scratch.buffer[uv_idx];
                        debug_assert!(
                            du != NO_VERTEX && dv != NO_VERTEX && duv != NO_VERTEX,
                            "quad neighbor without vertex: d={d} at ({x},{y},{z})"
                        );

                        // Winding: bit 0 of `flags` tells which side of the
                        // surface the negative corner is on; it decides the
                        // triangle orientation so normals point outward.
                        // TODO(mesh): validate winding with a signed-volume
                        // test on a sphere before trusting it.
                        if flags & 1 != 0 {
                            scratch.indices.extend([b, du, duv, b, duv, dv]);
                        } else {
                            scratch.indices.extend([b, duv, du, b, dv, duv]);
                        }
                    }
                }
            }
        }
    }
}


//-------------------------------|| HELPERS ||--------------------------------//

/// Builds the 8-corner inside mask: bit i set = corner i is inside (< level).
#[inline]
fn corner_flags(corners: &[f32; 8], level: f32) -> u8 {
    let mut flags = 0u8;
    for (i, &density) in corners.iter().enumerate() {
        if density < level {
            flags |= 1 << i;
        }
    }
    flags
}

/// A voxel is a boundary voxel (and gets a vertex) unless empty or full.
#[inline]
fn is_boundary(flags: u8) -> bool {
    flags != 0x00 && flags != 0xff
}

/// Vertex position of a boundary voxel: average of the surface crossings on
/// all crossed edges, chunk-local coordinates.
fn voxel_vertex(
    corners: &[f32; 8],
    flags: u8,
    level: f32,
    base: [f32; 3],
    voxel_size: [f32; 3],
) -> [f32; 3] {
    let crossed = CROSSED_EDGES[flags as usize];
    let mut sum = [0.0f32; 3];
    let mut count = 0.0f32;

    for e in 0..12 {
        if crossed & (1 << e) == 0 {
            continue;
        }
        let a = CUBE_EDGES[2 * e] as usize;
        let b = CUBE_EDGES[2 * e + 1] as usize;

        // Interpolation factor along the edge a-b
        let t = (level - corners[a]) / (corners[b] - corners[a]);

        // Corner position: base + corner offset (one voxel per axis bit).
        for axis in 0..3 {
            let pa = base[axis] + ((a >> axis) & 1) as f32 * voxel_size[axis];
            let pb = base[axis] + ((b >> axis) & 1) as f32 * voxel_size[axis];
            sum[axis] += pa + (pb - pa) * t;
        }
        count += 1.0;
    }

    [sum[0] / count, sum[1] / count, sum[2] / count]
}


//-------------------------------|| TESTS ||--------------------------------//

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cube_edges_cover_12_edges_in_expected_order() {
        // The first three edges are the negative-corner axes edges.
        assert_eq!(&CUBE_EDGES[0..6], &[0, 1, 0, 2, 0, 4]);
        // 24 entries = 12 distinct pairs.
        let mut seen = [false; 28]; // edge id = min*4 + delta index, bounded
        for e in 0..12 {
            let a = CUBE_EDGES[2 * e] as usize;
            let b = CUBE_EDGES[2 * e + 1] as usize;
            assert!(a < b, "edges must be stored as (low, high)");
            let id = a * 4 + (b - a).trailing_zeros() as usize;
            assert!(id < 28, "edge id out of bound");
            assert!(!seen[id], "edge ({a},{b}) duplicated");
            seen[id] = true;
        }
    }

    #[test]
    fn crossed_edges_table_matches_definition() {
        for config in 0..256usize {
            let mut expected = 0u16;
            for e in 0..12 {
                let a = config & (1 << CUBE_EDGES[2 * e]) != 0;
                let b = config & (1 << CUBE_EDGES[2 * e + 1]) != 0;
                if a != b {
                    expected |= 1 << e;
                }
            }
            assert_eq!(CROSSED_EDGES[config], expected, "config {config}");
        }
    }

    #[test]
    fn sphere_mesh_is_well_formed() {
        // Sphere SDF: standard sign convention, negative inside.
        // density = distance to center - radius.
        let samples = [17, 17, 17]; // 16^3 voxels
        let radius = 8.0f32;
        let center = [8.0f32, 8.0f32, 8.0f32];

        let mut grid = crate::densities::Densities::new(samples);
        grid.generate(
            &|p: [f32; 3]| {
                let dx = p[0] - center[0];
                let dy = p[1] - center[1];
                let dz = p[2] - center[2];
                (dx * dx + dy * dy + dz * dz).sqrt() - radius
            },
            [0.0; 3],
            [1.0; 3],
        );

        let sn = SurfaceNets::new(0.0);
        let mut scratch = MeshScratch::new();
        sn.compute_mesh(&mut scratch, &grid, &MeshParams { voxel_size: [1.0; 3] });

        assert!(!scratch.vertices.is_empty(), "sphere must produce vertices");
        // Every triangle: 3 valid, distinct indices.
        for tri in scratch.indices.chunks_exact(3) {
            let [a, b, c] = [tri[0] as usize, tri[1] as usize, tri[2] as usize];
            assert!(a < scratch.vertices.len(), "index out of range");
            assert!(b < scratch.vertices.len(), "index out of range");
            assert!(c < scratch.vertices.len(), "index out of range");
            assert_ne!(a, b);
            assert_ne!(b, c);
            assert_ne!(a, c);
        }
        // TODO(mesh): signed volume of the closed mesh > 0 (validates winding),
        // and vertex count close to the expected ~O(4*pi*r^2) surface voxels.
    }
}
