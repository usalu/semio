//! 🔄️ EN 1999-1-3 fatigue: bilinear S–N curve and Palmgren–Miner damage of stress-range spectra. SI units (Pa, cycles).
//! 🔬 Independent reference: the numpy implementation of `🧰️scripts/en1999-wave4/miner_ref.py`.

/// 📎️ The three cycle numbers of the S–N curve: `n_c` the reference of Δσ_C, `n_d` the knee and `n_l` the cut-off.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cycles { pub n_c: f64, pub n_d: f64, pub n_l: f64 }

impl Cycles {
    /// 📈 Knee stress Δσ_D = Δσ_C·(N_C/N_D)^(1/m1).
    pub fn delta_sigma_d(&self, delta_sigma_c: f64, m1: f64) -> f64 { delta_sigma_c * (self.n_c / self.n_d).powf(1.0 / m1.max(1e-6)) }

    /// 📈 Cut-off stress Δσ_L = Δσ_D·(N_D/N_L)^(1/m2).
    pub fn delta_sigma_l(&self, delta_sigma_c: f64, m1: f64, m2: f64) -> f64 { self.delta_sigma_d(delta_sigma_c, m1) * (self.n_d / self.n_l).powf(1.0 / m2.max(1e-6)) }

    /// 📈 Bi-linear S–N: Δσ_R(N) with m1 up to N_D, m2 up to N_L and the constant cut-off beyond.
    pub fn fatigue_strength_pa(&self, delta_sigma_c: f64, m1: f64, m2: f64, n_cycles: f64) -> f64 {
        if n_cycles <= 0.0 { return delta_sigma_c; }
        if n_cycles <= self.n_d { return delta_sigma_c * (self.n_c / n_cycles).powf(1.0 / m1.max(1e-6)); }
        if n_cycles >= self.n_l { return self.delta_sigma_l(delta_sigma_c, m1, m2); }
        self.delta_sigma_d(delta_sigma_c, m1) * (self.n_d / n_cycles).powf(1.0 / m2.max(1e-6))
    }

    /// 🔁 Endurance N(Δσ) of the S–N curve; infinite below the cut-off Δσ_L.
    pub fn cycles_to_failure(&self, delta_sigma: f64, delta_sigma_c: f64, m1: f64, m2: f64) -> f64 {
        if delta_sigma <= 0.0 { return f64::INFINITY; }
        let d = self.delta_sigma_d(delta_sigma_c, m1);
        if delta_sigma >= d { return self.n_c * (delta_sigma_c / delta_sigma).powf(m1); }
        if delta_sigma < self.delta_sigma_l(delta_sigma_c, m1, m2) { return f64::INFINITY; }
        self.n_d * (d / delta_sigma).powf(m2)
    }

    /// 🧮 Palmgren–Miner damage D = n/N of one block, evaluated at γ_Ff·γ_Mf·|Δσ|: a range is a magnitude, whatever sign was entered.
    pub fn damage(&self, delta_sigma: f64, n_cycles: f64, delta_sigma_c: f64, m1: f64, m2: f64, gamma_ff: f64, gamma_mf: f64) -> f64 {
        let n_allow = self.cycles_to_failure(delta_sigma.abs() * gamma_ff * gamma_mf, delta_sigma_c, m1, m2);
        if n_allow.is_infinite() { 0.0 } else { n_cycles / n_allow }
    }

    /// 🧮 Palmgren–Miner damage D = Σ n_i/N_i of a stress-range spectrum given as `(Δσ_i, n_i)` blocks.
    pub fn spectrum_damage(&self, blocks: &[(f64, f64)], delta_sigma_c: f64, m1: f64, m2: f64, gamma_ff: f64, gamma_mf: f64) -> f64 {
        blocks.iter().map(|(ds, n)| self.damage(*ds, *n, delta_sigma_c, m1, m2, gamma_ff, gamma_mf)).sum()
    }
}

/// 📊 Equivalent constant-amplitude range Δσ_eq = (Σ n_i·Δσ_i^m / Σ n_i)^(1/m) of a spectrum for the slope `m`.
pub fn equivalent_range(blocks: &[(f64, f64)], m: f64) -> f64 {
    let n: f64 = blocks.iter().map(|b| b.1).sum();
    if n <= 0.0 || m <= 0.0 { return 0.0; }
    (blocks.iter().map(|(ds, k)| k * ds.powf(m)).sum::<f64>() / n).powf(1.0 / m)
}

#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
