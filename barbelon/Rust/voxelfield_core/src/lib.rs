pub mod surfacenets;
pub mod densities;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sphere_obj_mesh_test() {
        // Sphere SDF: standard sign convention, negative inside.
        // density = distance to center - radius.
        let samples = [65, 65, 65]; // 64^3 voxels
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
            [0.25; 3],
        );

        let sn = crate::surfacenets::SurfaceNets::new(0.0);
        let mut scratch = crate::surfacenets::MeshScratch::new();
        sn.compute_mesh(&mut scratch, &grid, &crate::surfacenets::MeshParams { voxel_size: [1.0; 3] });

        // Export the mesh to a .obj file for visual inspection.
        let mut obj = String::from("# surface nets sphere test\n");
        for v in &scratch.vertices {
            obj.push_str(&format!("v {} {} {}\n", v[0], v[1], v[2]));
        }
        // OBJ faces are 1-based. If the sphere renders inside-out in the
        // viewer, the winding is inverted (see the ADR sign convention).
        for tri in scratch.indices.chunks_exact(3) {
            obj.push_str(&format!("f {} {} {}\n", tri[0] + 1, tri[1] + 1, tri[2] + 1));
        }
        std::fs::write("sphere.obj", obj).expect("failed to write sphere.obj");
    }
}
