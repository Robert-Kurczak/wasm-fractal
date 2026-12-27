use crate::math::complex::{Complex, ComplexPlane};
use crate::math::vector::Vector2;

pub struct FractalParams {
    pub plane: ComplexPlane,
    pub resolution: Vector2<usize>,
    pub max_iterations: usize,
    pub color_rgb: [u8; 3],
}

pub struct Fractal {
    pub buffer: Vec<u8>,
}

impl Fractal {
    pub fn new() -> Self {
        Self { buffer: vec![] }
    }

    pub fn generate(&mut self, params: &FractalParams) {
        self.buffer
            .reserve(params.resolution.x * params.resolution.y * 4);

        self.buffer = (0..params.resolution.y)
            .flat_map(|y_coord| (0..params.resolution.x).map(move |x_coord| (x_coord, y_coord)))
            .flat_map(|coords| self.calculate_pixel(&params, coords))
            .collect();
    }

    pub fn get_buffer(&self) -> *const u8 {
        self.buffer.as_ptr()
    }

    fn calculate_pixel(
        &self,
        params: &FractalParams,
        (x_coord, y_coord): (usize, usize),
    ) -> [u8; 4] {
        let mut value = Complex::new(0.0, 0.0);
        let point_c = self.map_coord_to_complex(x_coord, y_coord, &params);

        for i in 0..params.max_iterations {
            value = (value * value) + point_c;

            if value.get_squared_modulus() > 4.0 {
                return self.map_iteration_to_color(i, &params);
            }
        }

        return [0, 0, 0, 255];
    }

    fn map_iteration_to_color(&self, iteration: usize, params: &FractalParams) -> [u8; 4] {
        let factor = iteration as f64 / params.max_iterations as f64;

        [
            (params.color_rgb[0] as f64 * factor) as u8,
            (params.color_rgb[1] as f64 * factor) as u8,
            (params.color_rgb[2] as f64 * factor) as u8,
            255,
        ]
    }

    fn map_coord_to_complex(
        &self,
        x_coord: usize,
        y_coord: usize,
        params: &FractalParams,
    ) -> Complex {
        let real_width = params.plane.max_real - params.plane.min_real;
        let real_factor = real_width / (params.resolution.x - 1) as f64;
        let real_offset = x_coord as f64 * real_factor;

        let imaginary_width = params.plane.max_imaginary - params.plane.min_imaginary;
        let imaginary_factor = imaginary_width / (params.resolution.y - 1) as f64;
        let imaginary_offset = y_coord as f64 * imaginary_factor;

        Complex {
            real: params.plane.min_real + real_offset,
            imaginary: params.plane.min_imaginary + imaginary_offset,
        }
    }
}
