use wasm_bindgen::prelude::wasm_bindgen;

use crate::{
    fractal::fractal::{Fractal, FractalParams},
    math::{complex::ComplexPlane, vector::Vector2},
};

#[wasm_bindgen]
pub struct Renderer {
    fractal: Fractal,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            fractal: Fractal::new(),
        }
    }

    pub fn render(&mut self) -> *const u8 {
        let params = FractalParams {
            plane: ComplexPlane {
                min_real: -2.0,
                max_real: 0.47,
                min_imaginary: -1.12,
                max_imaginary: 1.12,
            },
            resolution: Vector2::<usize> { x: 1024, y: 1024 },
            max_iterations: 1000,
            color_rgb: [150, 20, 255],
        };

        self.fractal.generate(params);
        self.fractal.get_buffer()
    }
}
