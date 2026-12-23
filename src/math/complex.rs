pub struct ComplexPlane {
    pub min_real: f64,
    pub max_real: f64,
    pub min_imaginary: f64,
    pub max_imaginary: f64,
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub struct Complex {
    pub real: f64,
    pub imaginary: f64,
}

impl Complex {
    pub fn new(real: f64, imaginary: f64) -> Complex {
        Complex { real, imaginary }
    }

    pub fn get_squared_modulus(&self) -> f64 {
        self.real * self.real + self.imaginary * self.imaginary
    }
}

impl std::ops::Add for Complex {
    type Output = Complex;

    fn add(self, rhs: Self) -> Self::Output {
        Complex {
            real: self.real + rhs.real,
            imaginary: self.imaginary + rhs.imaginary,
        }
    }
}

impl std::ops::Sub for Complex {
    type Output = Complex;

    fn sub(self, rhs: Self) -> Self::Output {
        Complex {
            real: self.real - rhs.real,
            imaginary: self.imaginary - rhs.imaginary,
        }
    }
}

impl std::ops::Mul for Complex {
    type Output = Complex;

    fn mul(self, rhs: Self) -> Self::Output {
        Complex {
            real: (self.real * rhs.real) - (self.imaginary * rhs.imaginary),
            imaginary: (self.imaginary * rhs.real) + (self.real * rhs.imaginary),
        }
    }
}

impl std::ops::Div for Complex {
    type Output = Complex;

    fn div(self, rhs: Self) -> Self::Output {
        let denominator = (rhs.real * rhs.real) + (rhs.imaginary * rhs.imaginary);

        Complex {
            real: ((self.real * rhs.real) + (self.imaginary * rhs.imaginary)) / denominator,
            imaginary: ((self.imaginary * rhs.real) - (self.real * rhs.imaginary)) / denominator,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addition_test() {
        let complex_a = Complex::new(1.0, 2.0);
        let complex_b = Complex::new(3.0, 4.0);

        let result = complex_a + complex_b;
        let expected_result = Complex::new(4.0, 6.0);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn subtraction_test() {
        let complex_a = Complex::new(3.0, 4.0);
        let complex_b = Complex::new(1.0, 2.0);

        let result = complex_a - complex_b;
        let expected_result = Complex::new(2.0, 2.0);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn multiplication_test() {
        let complex_a = Complex::new(3.0, 4.0);
        let complex_b = Complex::new(1.0, 2.0);

        let result = complex_a * complex_b;
        let expected_result = Complex::new(-5.0, 10.0);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn division_test() {
        let complex_a = Complex::new(3.0, 4.0);
        let complex_b = Complex::new(1.0, 2.0);

        let result = complex_a / complex_b;
        let expected_result = Complex::new(2.2, -0.4);

        assert_eq!(result, expected_result);
    }

    #[test]
    fn squared_modulus_test() {
        let complex_a = Complex::new(3.0, 4.0);

        let result = complex_a.get_squared_modulus();
        let expected_result = 25.0;

        assert_eq!(result, expected_result);
    }
}
