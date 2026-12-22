//! 🌀️ Evaluates complex logarithms, powers, and circular and hyperbolic functions.

use super::{Complex, Eval, Fail, Val, NUM};

impl Complex {
    fn parts(self, real: f64, imaginary: f64) -> Self { Self { real, imaginary, ..self } }

    fn logarithm(self) -> Eval<(f64, f64)> {
        let scale = self.real.abs().max(self.imaginary.abs());
        if scale == 0.0 { return Err(NUM); }
        let ratio = self.real.abs().min(self.imaginary.abs()) / scale;
        let magnitude = scale.ln() + (ratio * ratio).ln_1p() / 2.0;
        Ok((magnitude, self.imaginary.atan2(self.real)))
    }

    fn tangent(self) -> Self {
        let (sine, cosine) = self.real.sin_cos();
        if self.imaginary.abs() < 1.0 {
            let sinh = self.imaginary.sinh();
            let denominator = cosine * cosine + sinh * sinh;
            return self.parts(sine * cosine / denominator, sinh * self.imaginary.cosh() / denominator);
        }
        let attenuation = (-2.0 * self.imaginary.abs()).exp();
        let denominator = 1.0 + 2.0 * (cosine * cosine - sine * sine) * attenuation + attenuation * attenuation;
        self.parts(4.0 * sine * cosine * attenuation / denominator,
            ((1.0 - attenuation * attenuation) / denominator).copysign(self.imaginary))
    }

    fn circular(self, cosine: bool) -> Self {
        let (sine, cos) = self.real.sin_cos();
        let (sinh, cosh) = (self.imaginary.sinh(), self.imaginary.cosh());
        if cosine { self.parts(cos * cosh, -sine * sinh) } else { self.parts(sine * cosh, cos * sinh) }
    }

    fn hyperbolic(self, cosine: bool) -> Self {
        let (sine, cos) = self.imaginary.sin_cos();
        let (sinh, cosh) = (self.real.sinh(), self.real.cosh());
        if cosine { self.parts(cosh * cos, sinh * sine) } else { self.parts(sinh * cos, cosh * sine) }
    }

    fn power(self, exponent: f64) -> Eval<Self> {
        if self.real == 0.0 && self.imaginary == 0.0 && exponent < 0.0 { return Err(NUM); }
        if exponent == 0.0 { return Ok(self.parts(1.0, 0.0)); }
        if self.real == 0.0 && self.imaginary == 0.0 { return Ok(self); }
        if exponent.fract() == 0.0 && exponent.abs() <= 64.0 {
            let mut factor = if exponent < 0.0 { self.reciprocal()? } else { self };
            let mut exponent = exponent.abs() as u32;
            let mut result = self.parts(1.0, 0.0);
            while exponent != 0 {
                if exponent & 1 == 1 { result = result.multiplied(factor); }
                exponent >>= 1;
                if exponent != 0 { factor = factor.multiplied(factor); }
            }
            return Ok(result);
        }
        if self.imaginary == 0.0 && self.real > 0.0 {
            return Ok(self.parts(self.real.powf(exponent), 0.0));
        }
        let (log_radius, angle) = self.logarithm()?;
        let magnitude = (log_radius * exponent).exp();
        let (sine, cosine) = (angle * exponent).sin_cos();
        Ok(self.parts(magnitude * cosine, magnitude * sine))
    }

    pub(super) fn transcendental(self, name: &str, exponent: Option<f64>) -> Eval<Val> {
        let output = match name {
            "IMPOWER" => self.power(exponent.ok_or(NUM)?)?,
            "IMLN" | "IMLOG10" | "IMLOG2" => {
                let (real, imaginary) = self.logarithm()?;
                let factor = match name {
                    "IMLOG10" => std::f64::consts::LOG10_E,
                    "IMLOG2" => std::f64::consts::LOG2_E,
                    _ => 1.0,
                };
                self.parts(real * factor, imaginary * factor)
            }
            "IMSIN" | "IMCSC" => self.circular(false),
            "IMCOS" | "IMSEC" => self.circular(true),
            "IMSINH" | "IMCSCH" => self.hyperbolic(false),
            "IMCOSH" | "IMSECH" => self.hyperbolic(true),
            "IMTAN" | "IMCOT" => self.tangent(),
            _ => return Err(Fail::Unsupported),
        };
        if matches!(name, "IMCSC" | "IMSEC" | "IMCSCH" | "IMSECH" | "IMCOT") {
            return output.reciprocal()?.text();
        }
        output.text()
    }
}
