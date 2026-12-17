//! 🧮️ Small dense kernels of the block iteration: the symmetric Jacobi eigensolver, the Cholesky factor and the row-wise block products over interleaved `n × m` blocks.

/// 🎯 Eigenpairs of the symmetric `m × m` matrix `a` (row-major) by cyclic Jacobi: values descending and the matching eigenvectors as columns of the returned row-major matrix (`vectors[row * m + pair]`).
pub fn symmetric_eigen_descending(a: &[f64], m: usize) -> (Vec<f64>, Vec<f64>) {
    let mut matrix = a.to_vec();
    let mut vectors = vec![0.0; m * m];
    for index in 0..m { vectors[index * m + index] = 1.0; }
    for _ in 0..100 {
        let off: f64 = (0..m).map(|p| (p + 1..m).map(|q| matrix[p * m + q].powi(2)).sum::<f64>()).sum();
        let norm: f64 = matrix.iter().map(|value| value * value).sum();
        if off.sqrt() <= 1e-15 * (norm.sqrt() + f64::MIN_POSITIVE) { break; }
        for p in 0..m {
            for q in p + 1..m {
                let apq = matrix[p * m + q];
                if apq == 0.0 { continue; }
                let theta = (matrix[q * m + q] - matrix[p * m + p]) / (2.0 * apq);
                let t = if theta >= 0.0 { 1.0 / (theta + theta.hypot(1.0)) } else { -1.0 / (-theta + theta.hypot(1.0)) };
                let c = 1.0 / (t * t + 1.0).sqrt();
                let s = t * c;
                for k in 0..m {
                    let (akp, akq) = (matrix[k * m + p], matrix[k * m + q]);
                    matrix[k * m + p] = c * akp - s * akq;
                    matrix[k * m + q] = s * akp + c * akq;
                }
                for k in 0..m {
                    let (apk, aqk) = (matrix[p * m + k], matrix[q * m + k]);
                    matrix[p * m + k] = c * apk - s * aqk;
                    matrix[q * m + k] = s * apk + c * aqk;
                }
                for k in 0..m {
                    let (vkp, vkq) = (vectors[k * m + p], vectors[k * m + q]);
                    vectors[k * m + p] = c * vkp - s * vkq;
                    vectors[k * m + q] = s * vkp + c * vkq;
                }
            }
        }
    }
    let mut order: Vec<usize> = (0..m).collect();
    order.sort_by(|&left, &right| matrix[right * m + right].total_cmp(&matrix[left * m + left]));
    let values = order.iter().map(|&index| matrix[index * m + index]).collect();
    let mut sorted = vec![0.0; m * m];
    for (new, &old) in order.iter().enumerate() { for row in 0..m { sorted[row * m + new] = vectors[row * m + old]; } }
    (values, sorted)
}

/// 📐 The upper Cholesky factor `R` (`RᵀR = G`, row-major) of the symmetric `m × m` matrix whose upper triangle is `g`, or `None` when it is not positive definite.
pub fn cholesky_upper(g: &[f64], m: usize) -> Option<Vec<f64>> {
    let mut r = vec![0.0; m * m];
    for row in 0..m {
        for column in row..m {
            let sum: f64 = (0..row).map(|k| r[k * m + row] * r[k * m + column]).sum();
            let value = g[row * m + column] - sum;
            if row == column {
                if !(value > 0.0) || !value.is_finite() { return None; }
                r[row * m + row] = value.sqrt();
            } else {
                r[row * m + column] = value / r[row * m + row];
            }
        }
    }
    Some(r)
}

/// ➗ Replaces every row `y` of `rows` by `y R⁻¹`.
pub fn right_divide_upper(rows: &mut [f64], r: &[f64], m: usize) {
    for row in rows.chunks_exact_mut(m) {
        for column in 0..m {
            let sum: f64 = (0..column).map(|k| row[k] * r[k * m + column]).sum();
            row[column] = (row[column] - sum) / r[column * m + column];
        }
    }
}

/// ✖ `out = rows · q` for each `m`-wide row (`q` row-major `m × m`).
pub fn rotate_row(row: &[f64], q: &[f64], m: usize, out: &mut [f64]) {
    out.fill(0.0);
    for (k, &value) in row.iter().enumerate() {
        for (slot, &weight) in out.iter_mut().zip(&q[k * m..k * m + m]) { *slot += value * weight; }
    }
}

/// 🔢 Adds the upper triangle of the outer product `aᵀ b` of two `m`-wide rows into `gram`.
pub fn accumulate_gram(gram: &mut [f64], a: &[f64], b: &[f64], m: usize) {
    for row in 0..m {
        let value = a[row];
        for (slot, &other) in gram[row * m + row..row * m + m].iter_mut().zip(&b[row..m]) { *slot += value * other; }
    }
}

/// 🕸 `out[i, :] = Σ_j A[i, j] x[j, :]` for the rows `lo..hi` of a compressed sparse row matrix over `m`-wide interleaved blocks.
pub fn spmv_rows(pointer: &[u32], index: &[u32], value: &[f64], x: &[f64], out: &mut [f64], m: usize, lo: usize, hi: usize) {
    for row in lo..hi {
        let target = &mut out[row * m..row * m + m];
        target.fill(0.0);
        for entry in pointer[row] as usize..pointer[row + 1] as usize {
            let source = index[entry] as usize * m;
            let weight = value[entry];
            for (slot, &other) in target.iter_mut().zip(&x[source..source + m]) { *slot += weight * other; }
        }
    }
}
