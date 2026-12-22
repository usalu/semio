//! 📐️ Bounded numeric matrix operations with partial pivoting.

use super::{Calc, Eval, Fail, NUM, VALUE};

const MAX_AXIS: usize = 64;

pub(super) fn work(calc: &Calc<'_>, rows: usize, inner: usize, cols: usize) -> Eval<()> {
    if rows == 0 || inner == 0 || cols == 0 { return Err(VALUE); }
    if rows > MAX_AXIS || inner > MAX_AXIS || cols > MAX_AXIS { return Err(Fail::Unsupported); }
    calc.spend(rows.checked_mul(inner).and_then(|n| n.checked_mul(cols)).ok_or(Fail::Unsupported)?)
}

fn checked(value: f64) -> Eval<f64> { if value.is_finite() { Ok(value) } else { Err(NUM) } }

pub(super) fn multiply(calc: &Calc<'_>, left: &[f64], right: &[f64], rows: usize, inner: usize, cols: usize) -> Eval<Vec<f64>> {
    work(calc, rows, inner, cols)?;
    let mut result = vec![0.0; rows * cols];
    for row in 0..rows { for col in 0..cols {
        let mut sum = 0.0;
        for k in 0..inner { sum = checked(sum + left[row * inner + k] * right[k * cols + col])?; }
        result[row * cols + col] = sum;
    }}
    Ok(result)
}

pub(super) fn eliminate(calc: &Calc<'_>, mut source: Vec<f64>, n: usize, inverse: bool) -> Eval<(f64, Vec<f64>)> {
    work(calc, n, n, n)?;
    let mut output = if inverse { (0..n*n).map(|i| if i / n == i % n { 1.0 } else { 0.0 }).collect() } else { Vec::new() };
    let mut determinant = 1.0;
    for col in 0..n {
        let pivot = (col..n).max_by(|a, b| source[*a*n+col].abs().total_cmp(&source[*b*n+col].abs())).ok_or(VALUE)?;
        if source[pivot*n+col] == 0.0 { return if inverse { Err(NUM) } else { Ok((0.0, output)) }; }
        if pivot != col {
            for k in 0..n { source.swap(col*n+k, pivot*n+k); if inverse { output.swap(col*n+k, pivot*n+k); } }
            determinant = -determinant;
        }
        let diagonal = source[col*n+col];
        if !inverse { determinant = checked(determinant * diagonal)?; }
        if inverse {
            for k in 0..n { source[col*n+k] = checked(source[col*n+k] / diagonal)?; output[col*n+k] = checked(output[col*n+k] / diagonal)?; }
        }
        for row in (if inverse { 0 } else { col + 1 })..n {
            if row == col { continue; }
            let factor = if inverse { source[row*n+col] } else { checked(source[row*n+col] / diagonal)? };
            for k in col..n { source[row*n+k] = checked(source[row*n+k] - factor * source[col*n+k])?; }
            if inverse { for k in 0..n { output[row*n+k] = checked(output[row*n+k] - factor * output[col*n+k])?; } }
        }
    }
    Ok((determinant, output))
}
