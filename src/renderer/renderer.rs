use std::num::ParseIntError;

use wasm_bindgen::prelude::wasm_bindgen;

use crate::{
    fractal::fractal::{Fractal, FractalParams},
    math::{complex::ComplexPlane, vector::Vector2},
};

const DEFAULT_PARAMS: FractalParams = FractalParams {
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

#[wasm_bindgen]
pub struct Renderer {
    fractal: Fractal,
    current_params: FractalParams,
}

#[wasm_bindgen]
impl Renderer {
    #[wasm_bindgen(constructor)]
    pub fn new() -> Self {
        Self {
            fractal: Fractal::new(),
            current_params: DEFAULT_PARAMS,
        }
    }

    pub fn set_real_start(&mut self, value: f64) {
        if value > self.current_params.plane.max_real {
            println!("Ignoring invalid plane real start value: {}", value);
            println!(
                "Start value cannot be larger than end: {}",
                self.current_params.plane.max_real
            );
            return;
        }

        self.current_params.plane.min_real = value;
    }

    pub fn get_real_start(&self) -> f64 {
        self.current_params.plane.min_real
    }

    pub fn set_real_end(&mut self, value: f64) {
        if value < self.current_params.plane.min_real {
            println!("Ignoring invalid plane real end value: {}", value);
            println!(
                "End value cannot be smaller than start: {}",
                self.current_params.plane.min_real
            );
            return;
        }

        self.current_params.plane.max_real = value;
    }

    pub fn get_real_end(&self) -> f64 {
        self.current_params.plane.max_real
    }

    pub fn set_imaginary_start(&mut self, value: f64) {
        if value > self.current_params.plane.max_imaginary {
            println!("Ignoring invalid plane imaginary start value: {}", value);
            println!(
                "Start value cannot be larger than end: {}",
                self.current_params.plane.max_imaginary
            );
            return;
        }

        self.current_params.plane.min_imaginary = value;
    }

    pub fn get_imaginary_start(&self) -> f64 {
        self.current_params.plane.min_imaginary
    }

    pub fn set_imaginary_end(&mut self, value: f64) {
        if value < self.current_params.plane.max_imaginary {
            println!("Ignoring invalid plane imaginary end value: {}", value);
            println!(
                "End value cannot be smaller than start: {}",
                self.current_params.plane.min_imaginary
            );
            return;
        }

        self.current_params.plane.max_imaginary = value;
    }

    pub fn get_imaginary_end(&self) -> f64 {
        self.current_params.plane.max_imaginary
    }

    pub fn set_resolution_width(&mut self, value: usize) {
        self.current_params.resolution.x = value;
    }

    pub fn get_resolution_width(&mut self) -> usize {
        self.current_params.resolution.x
    }

    pub fn set_resolution_height(&mut self, value: usize) {
        self.current_params.resolution.y = value;
    }

    pub fn get_resolution_height(&mut self) -> usize {
        self.current_params.resolution.y
    }

    pub fn set_max_iterations(&mut self, value: usize) {
        self.current_params.max_iterations = value;
    }

    pub fn get_max_iterations(&mut self) -> usize {
        self.current_params.max_iterations
    }

    pub fn set_color_rgb(&mut self, rgb: &str) {
        let parsed_colors: Vec<u8> = match rgb
            .trim()
            .split(",")
            .map(|value| value.parse::<u8>())
            .collect::<Result<Vec<u8>, ParseIntError>>()
        {
            Ok(colors) => colors,
            Err(_) => {
                println!("Couldn't parse color from: {}", rgb);
                return;
            }
        };

        let color_array: [u8; 3] = match parsed_colors.try_into() {
            Ok(value) => value,
            Err(_) => {
                println!("Expected only 3 color components");
                return;
            }
        };

        self.current_params.color_rgb = color_array;
    }

    pub fn get_color_rgb(&self) -> String {
        let color = self.current_params.color_rgb;
        format!("{},{},{}", color[0], color[1], color[2])
    }

    pub fn reset_params(&mut self) {
        self.current_params = DEFAULT_PARAMS;
    }

    pub fn render(&mut self) -> *const u8 {
        self.fractal.generate(&self.current_params);
        self.fractal.get_buffer()
    }
}
