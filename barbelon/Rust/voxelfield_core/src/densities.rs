/*
The densities module that manages terrain data generation, storage and extraction.

Single data source of the mesher (`surfacenets`), which never calls the SDF itself.
Pipeline: generate (first visit) OR load (already saved / player-edited),
then serve corner lookups to the mesher without allocating.
*/

//-------------------------------|| PUBLIC TRAIT DensityGenerator ||--------------------------------//

/// Anything that can produce density values: SDF, noise stack, test mock.
///
/// `position` is the sample point in chunk local coordinates; multiply by
/// voxel size upstream if the field expects world units.
pub trait DensityGenerator {
    fn sample(&self, position: [f32; 3]) -> f32;
}

/// Convenience impl: a plain closure is a valid generator.
impl<F: Fn([f32; 3]) -> f32> DensityGenerator for F {
    fn sample(&self, position: [f32; 3]) -> f32 {
        self(position)
    }
}


//-------------------------------|| PUBLIC Densities ||--------------------------------//

/// A density grid for one chunk, stored as a flat row-major buffer.
///
/// Layout: grid points, not voxels. A chunk of `n` subdivisions per axis
/// stores `(n+1)^3` samples, so that each voxel can read its 8 corners.
/// Row-major with x as the unit stride: `idx = x + y*nx + z*nx*ny`.
pub struct Densities {
    /// Number of samples per axis (subdivisions + 1).
    dims: [usize; 3],
    /// Flat density buffer, row-major, len = nx*ny*nz.
    data: Vec<f32>,
}

impl Densities {
    /// Allocates an empty (zero-filled) grid for the given sample counts.
    pub fn new(dims: [usize; 3]) -> Self {
        let len: usize = buffer_len(dims);
        Self { dims, data: vec![0.0; len] }
    }

    /// Reuses the existing allocation, resetting all densities to zero.
    /// Keeps capacity: no reallocation between chunks of the same size.
    pub fn reset(&mut self, dims: [usize; 3]) {
        self.dims = dims;
        self.data.clear();
        self.data.resize(buffer_len(dims), 0.0);
    }

    /// Getter for the `dims` field.
    #[inline]
    pub fn dims(&self) -> [usize; 3] {
        self.dims
    }

    /// Translates vertex coordinates in 3D into 1D array coordinates.
    #[inline]
    fn idx(&self, x: usize, y: usize, z: usize) -> usize {
        debug_assert!(x < self.dims[0] && y < self.dims[1] && z < self.dims[2]);
        x + y * self.dims[0] + z * self.dims[0] * self.dims[1]
    }

    /// Retrieves the density data at the given vertex coordinate.
    #[inline]
    pub fn get(&self, x: usize, y: usize, z: usize) -> f32 {
        self.data[self.idx(x, y, z)]
    }

    /// Sets the density data at the given vertex coordinate.
    #[inline]
    pub fn set(&mut self, x: usize, y: usize, z: usize, density: f32) {
        let i = self.idx(x, y, z);
        self.data[i] = density;
    }

    /// Fills the 8 corner densities of voxel (x,y,z) without allocating.
    ///
    /// Corner order must match the mesher's `CUBE_CORNERS` table:
    /// (0,0,0),(1,0,0),(0,1,0),(1,1,0),(0,0,1),(1,0,1),(0,1,1),(1,1,1).
    pub fn densities_at(&self, x: usize, y: usize, z: usize, out: &mut [f32; 8]) {
        let (nx, ny, nz) = (self.dims[0], self.dims[1], self.dims[2]);
        debug_assert!(x + 1 < nx && y + 1 < ny && z + 1 < nz, "voxel out of range");
        let base = x + y * nx + z * nx * ny;
        // Stride of each corner relative to the (x,y,z) grid point.
        let corner_strides = [
            0,                  // (0,0,0)
            1,                  // (1,0,0)
            nx,                 // (0,1,0)
            nx + 1,             // (1,1,0)
            nx * ny,            // (0,0,1)
            nx * ny + 1,        // (1,0,1)
            nx * ny + nx,       // (0,1,1)
            nx * ny + nx + 1,   // (1,1,1)
        ];
        for (i, &s) in corner_strides.iter().enumerate() {
            out[i] = self.data[base + s];
        }
    }

    /// Pass 0 of the meshing pipeline: fills every grid point exactly once.
    ///
    /// `origin` is the chunk's world-space position, `voxel_size` the size
    /// of one cell along each axis.
    pub fn generate(
        &mut self,
        generator: &dyn DensityGenerator,
        origin: [f32; 3],
        voxel_size: [f32; 3],
    ) {
        let [nx, ny, nz] = self.dims;
        let mut i = 0;
        for z in 0..nz {
            for y in 0..ny {
                for x in 0..nx {
                    // x is the unit stride: sequential writes, cache friendly.
                    let position = [
                        origin[0] + x as f32 * voxel_size[0],
                        origin[1] + y as f32 * voxel_size[1],
                        origin[2] + z as f32 * voxel_size[2],
                    ];
                    self.data[i] = generator.sample(position);
                    i += 1;
                }
            }
        }
    }

    // TODO(quantization): store as i8/f16 internally, dequantize on read in
    // `densities_at` and `get`. Only this struct changes; the mesher still
    // sees f32. Profile first (Tracy) before adding the conversion cost.

    // TODO(save/load): versioned binary format, per-chunk files.
    // - magic + format version from day one (never bump without a migration),
    // - dims, then raw (later quantized) payload,
    // - save only chunks touched by player edits, not the whole world.
}


/// Computes the total length of the density array.
/// 
/// Checks potential overflows on the output length.
fn buffer_len(dims: [usize; 3]) -> usize {
    dims[0]
        .checked_mul(dims[1])
        .and_then(|v| v.checked_mul(dims[2]))
        .unwrap_or_else(|| panic!("grid of {:?} samples overflows usize", dims))
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_matches_manual_sampling() {
        let mut grid = Densities::new([3, 3, 3]); // 2^3 voxels
        grid.generate(&|p: [f32; 3]| p[0] + 10.0 * p[1] + 100.0 * p[2], [0.0; 3], [1.0; 3]);
        assert_eq!(grid.get(2, 0, 0), 2.0);
        assert_eq!(grid.get(0, 1, 0), 10.0);
        assert_eq!(grid.get(1, 1, 1), 111.0);
    }

    #[test]
    fn densities_at_reads_the_8_corners() {
        // Asymmetric dims: nx=3, ny=4, nz=3 -> a layout bug cannot hide.
        let mut grid = Densities::new([3, 4, 3]);
        for z in 0..3 {
            for y in 0..4 {
                for x in 0..3 {
                    grid.set(x, y, z, (x + 10 * y + 100 * z) as f32);
                }
            }
        }
        let mut out = [0.0f32; 8];
        grid.densities_at(1, 1, 1, &mut out);
        assert_eq!(out, [111.0, 112.0, 121.0, 122.0, 211.0, 212.0, 221.0, 222.0]);
    }

    #[test]
    fn reset_reuses_capacity() {
        let mut grid = Densities::new([4, 4, 4]);
        let cap = grid.data.capacity();
        grid.reset([4, 4, 4]);
        assert_eq!(grid.data.capacity(), cap);
        assert!(grid.data.iter().all(|&d| d == 0.0));
    }
}
