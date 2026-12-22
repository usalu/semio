//! 🌀️ Evaluates bounded integer-order Bessel functions.

use super::super::{finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

impl Calc<'_> {
    pub(super) fn bessel_function(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        if arguments.len() != 2 { return Err(VALUE); }
        let x = self.argument(home, arguments, 0)?.number()?;
        let order = self.argument(home, arguments, 1)?.number()?;
        self.spend(2048)?;
        bessel_value(name, x, order)
    }
}

fn bessel_value(name: &str, x: f64, order: f64) -> Eval<Val> {
    if !x.is_finite() || !order.is_finite() { return Err(NUM); }
    let order = order.trunc();
    if order < 0.0 || matches!(name, "BESSELK" | "BESSELY") && x <= 0.0 { return Err(NUM); }
    if order > 8.0 || x.abs() > 8.0 || matches!(name, "BESSELK" | "BESSELY") && x < 0.5 { return Err(Fail::Unsupported); }
    let n = order as u32;
    if x == 0.0 { return finite(if n == 0 { 1.0 } else { 0.0 }); }
    let n_f = f64::from(n);
    match name {
        "BESSELI" | "BESSELJ" => {
            let modified = name == "BESSELI";
            let mut term = 1.0;
            for k in 1..=n { term *= x * 0.5 / f64::from(k); }
            let (mut sum, mut compensation, mut magnitude) = (term, 0.0, term.abs());
            for k in 1..=96 {
                term *= (if modified { 1.0 } else { -1.0 }) * (x * 0.5).powi(2) / (f64::from(k) * f64::from(n + k));
                let corrected = term - compensation; let next = sum + corrected; compensation = (next - sum) - corrected; sum = next; magnitude += term.abs();
                if term.abs() <= sum.abs() * f64::EPSILON { break; }
            }
            if modified || magnitude * (8.0 * f64::EPSILON) <= sum.abs() * 1e-12 { return finite(sum); }
            let result = quadrature(std::f64::consts::PI, |t| (n_f * t - x * t.sin()).cos()) / std::f64::consts::PI;
            if result.abs() < 0.01 { Err(Fail::Unsupported) } else { finite(result) }
        }
        "BESSELK" => finite(quadrature(8.0, |t| (-x * t.cosh()).exp() * (n_f * t).cosh())),
        "BESSELY" => {
            let first = quadrature(std::f64::consts::PI, |t| (x * t.sin() - n_f * t).sin());
            let second = quadrature(8.0, |t| (-x * t.sinh()).exp() * 2.0 * if n % 2 == 0 { (n_f * t).cosh() } else { (n_f * t).sinh() });
            let difference = first - second;
            if difference.abs() < 0.032 || difference.abs() < (first.abs() + second.abs()) * 1e-3 { Err(Fail::Unsupported) } else { finite(difference / std::f64::consts::PI) }
        }
        _ => Err(VALUE),
    }
}

fn quadrature(upper: f64, function: impl Fn(f64) -> f64) -> f64 {
    const NODES: [f64; 8] = [0.09501250983763744, 0.2816035507792589, 0.4580167776572274, 0.6178762444026438, 0.755404408355003, 0.8656312023878318, 0.9445750230732326, 0.9894009349916499];
    const WEIGHTS: [f64; 8] = [0.1894506104550685, 0.1826034150449236, 0.16915651939500254, 0.14959598881657673, 0.12462897125553387, 0.09515851168249278, 0.06225352393864789, 0.027152459411754095];
    let width = upper / 32.0; let half = width * 0.5; let (mut sum, mut compensation) = (0.0, 0.0);
    for segment in 0..32 {
        let center = (f64::from(segment) + 0.5) * width;
        for (node, weight) in NODES.iter().zip(WEIGHTS) {
            let pair = weight * (function(center - half * node) + function(center + half * node));
            let corrected = pair - compensation; let next = sum + corrected; compensation = (next - sum) - corrected; sum = next;
        }
    }
    sum * half
}
