/*
Iso-function density source.

A density source for any callable `Fn([f32; 3]) -> f32`: an SDF written by
hand, a test primitive (sphere, plane), or an analytic formula.

For a source with real state (seed, parameters, noise stack), prefer a
dedicated struct implementing `DensityGenerator` directly
(see `heightmap.rs` for the pattern); do not hide that state in a closure.
*/

use super::DensityGenerator;


//-------------------------------|| PUBLIC IsoFunction ||--------------------------------//

/// Wraps a callable into a named, storable density source.
pub struct IsoFunction<F> {
    function: F,
}

impl<F> IsoFunction<F> where F: Fn([f32; 3]) -> f32 {
    /// Wraps the given density function.
    pub fn new(function: F) -> Self {
        Self { function }
    }

    /// Direct access to the wrapped function, if ever needed.
    pub fn f(self) -> F {
        self.function
    }
}

// Implement the DensityGenerator trait for Isofunction
impl<F: Fn([f32; 3]) -> f32> DensityGenerator for IsoFunction<F> {
    fn sample(&self, position: [f32; 3]) -> f32 {
        (self.function)(position)
    }
}


//-------------------------------|| TESTS ||--------------------------------//

#[cfg(test)]
mod tests {
    use super::*;
    use crate::densities::Densities;

    #[test]
    fn plane_through_the_grid() {
        // Horizontal plane at y = 4: negative (inside) below the plane.
        let field = IsoFunction::new(|p: [f32; 3]| p[1] - 4.0);
        let mut grid = Densities::new([5, 5, 5]);
        grid.generate(&field, [0.0; 3], [1.0; 3]);

        assert!(grid.get(0, 3, 0) < 0.0, "below the plane: inside");
        assert!(grid.get(0, 5, 0) > 0.0, "above the plane: outside");
        assert_eq!(grid.get(0, 4, 0), 0.0, "on the plane: at the level");
    }
}
