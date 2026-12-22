//! 📊️ Evaluates normal and lognormal worksheet distributions using [Cephes error-function approximations](https://netlib.org/cephes/).

use super::{finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

impl Calc<'_> {
    pub(super) fn distribution(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let count = arguments.len();
        let required = match name {
            "NORM.DIST" | "NORMDIST" | "LOGNORM.DIST" | "WEIBULL.DIST" | "WEIBULL" | "GAMMA.DIST" | "GAMMADIST" | "F.DIST" | "BINOM.DIST" | "BINOMDIST" | "NEGBINOM.DIST" => 4,
            "NORM.INV" | "NORMINV" | "LOGNORM.INV" | "LOGINV" | "LOGNORMDIST" | "EXPON.DIST" | "EXPONDIST" | "POISSON.DIST" | "POISSON" | "CHISQ.DIST" | "T.DIST" | "TDIST" | "F.DIST.RT" | "FDIST" | "F.INV" | "F.INV.RT" | "FINV" | "BINOM.INV" | "CRITBINOM" | "GAMMA.INV" | "GAMMAINV" | "NEGBINOMDIST" | "CONFIDENCE.T" | "CONFIDENCE.NORM" | "CONFIDENCE" => 3,
            "NORM.S.DIST" | "CHISQ.DIST.RT" | "CHIDIST" | "T.DIST.RT" | "T.DIST.2T" | "T.INV" | "T.INV.2T" | "TINV" | "CHISQ.INV" | "CHISQ.INV.RT" | "CHIINV" => 2,
            "NORMSDIST" | "NORM.S.INV" | "NORMSINV" | "GAMMA" | "GAMMALN" | "GAMMALN.PRECISE" | "ERF.PRECISE" | "ERFC" | "ERFC.PRECISE" | "PHI" | "GAUSS" => 1,
            "ERF" if (1..=2).contains(&count) => count,
            "BINOM.DIST.RANGE" if (3..=4).contains(&count) => count,
            "BETA.DIST" if (4..=6).contains(&count) => count,
            "BETADIST" | "BETA.INV" | "BETAINV" if (3..=5).contains(&count) => count,
            _ => return Err(VALUE),
        };
        if count != required { return Err(VALUE); }
        let mut values = [0.0; 6];
        let beta_upper = if name == "BETA.DIST" { Some(5) } else if matches!(name, "BETADIST" | "BETA.INV" | "BETAINV") { Some(4) } else { None };
        for index in 0..count {
            values[index] = if beta_upper == Some(index) && arguments[index].is_none() { 1.0 }
                else if name == "BINOM.DIST.RANGE" && index == 3 && arguments[index].is_none() { values[2] }
                else { self.argument(home, arguments, index)?.number()? };
        }
        self.spend(if matches!(name, "BINOM.INV" | "CRITBINOM") { 1024 } else if name == "BINOM.DIST.RANGE" { 256 } else if matches!(name, "BINOM.DIST" | "BINOMDIST" | "NEGBINOM.DIST" | "NEGBINOMDIST") { 128 } else if matches!(name, "BETA.INV" | "BETAINV" | "T.INV" | "T.INV.2T" | "TINV" | "CONFIDENCE.T" | "F.INV" | "F.INV.RT" | "FINV" | "GAMMA.INV" | "GAMMAINV" | "CHISQ.INV" | "CHISQ.INV.RT" | "CHIINV") { 6400 } else if matches!(name, "BETA.DIST" | "BETADIST" | "T.DIST" | "T.DIST.RT" | "T.DIST.2T" | "TDIST" | "F.DIST" | "F.DIST.RT" | "FDIST") { 128 } else if name.contains("INV") || matches!(name, "CONFIDENCE.NORM" | "CONFIDENCE") { 128 } else if matches!(name, "GAMMA.DIST" | "GAMMADIST" | "POISSON.DIST" | "POISSON" | "CHISQ.DIST" | "CHISQ.DIST.RT" | "CHIDIST") { 2048 } else { 1 })?;
        distribution_value(name, &values[..count])
    }
}

fn distribution_value(name: &str, values: &[f64]) -> Eval<Val> {
    match (name, values) {
        ("GAMMA.INV" | "GAMMAINV", [p, shape, scale]) => return gamma_inverse(*p, *shape, *scale, false).and_then(finite),
        ("CHISQ.INV", [p, degrees]) => return chi_inverse(*p, *degrees, false).and_then(finite),
        ("CHISQ.INV.RT" | "CHIINV", [p, degrees]) => return chi_inverse(*p, *degrees, true).and_then(finite),
        ("NEGBINOM.DIST", [failures, successes, probability, cumulative]) => return negative_binomial(*failures, *successes, *probability, *cumulative != 0.0).and_then(finite),
        ("NEGBINOMDIST", [failures, successes, probability]) => return negative_binomial(*failures, *successes, *probability, false).and_then(finite),
        ("BINOM.DIST" | "BINOMDIST" | "BINOM.DIST.RANGE" | "BINOM.INV" | "CRITBINOM", _) => return binomial_distribution(name, values),
        ("F.DIST" | "F.DIST.RT" | "FDIST" | "F.INV" | "F.INV.RT" | "FINV", _) => return fisher_distribution(name, values),
        ("T.INV", [probability, degrees]) => return student_inverse(*probability, *degrees, false).and_then(finite),
        ("T.INV.2T" | "TINV", [probability, degrees]) => return student_inverse(*probability, *degrees, true).and_then(finite),
        ("CONFIDENCE.T" | "CONFIDENCE.NORM" | "CONFIDENCE", [alpha, deviation, size]) => return confidence_interval(name, *alpha, *deviation, *size),
        ("T.DIST" | "T.DIST.RT" | "T.DIST.2T" | "TDIST", _) => return student_distribution(name, values),
        ("BETA.DIST" | "BETADIST" | "BETA.INV" | "BETAINV", _) => return beta_distribution(name, values),
        ("POISSON.DIST" | "POISSON", [x, mean, cumulative]) => {
            if *x < 0.0 || *mean < 0.0 { return Err(NUM); }
            let events = x.floor();
            if *mean == 0.0 { return finite(if *cumulative != 0.0 || events == 0.0 { 1.0 } else { 0.0 }); }
            if events >= 10_000.0 { return Err(Fail::Unsupported); }
            let shape = events + 1.0; let log_scale = gamma_log_scale(shape, *mean);
            return if *cumulative != 0.0 { regularized_gamma(shape, *mean, log_scale, true).and_then(finite) }
                else { finite((log_scale - mean.ln()).exp()) };
        }
        ("CHISQ.DIST", [x, degrees, cumulative]) => return chi_square(*x, *degrees, if *cumulative != 0.0 { Some(false) } else { None }),
        ("CHISQ.DIST.RT" | "CHIDIST", [x, degrees]) => return chi_square(*x, *degrees, Some(true)),
        ("ERF" | "ERF.PRECISE" | "ERFC" | "ERFC.PRECISE" | "PHI" | "GAUSS", _) => return error_function(name, values),
        ("GAMMA", [x]) => {
            if *x <= 0.0 && *x == x.trunc() { return Err(NUM); }
            let (logarithm, sign) = log_gamma_signed(*x);
            return finite(logarithm.exp().copysign(sign));
        }
        ("GAMMALN" | "GAMMALN.PRECISE", [x]) => {
            if *x <= 0.0 { return Err(NUM); }
            return finite(log_gamma_positive(*x));
        }
        ("GAMMA.DIST" | "GAMMADIST", [x, shape, scale, cumulative]) => {
            if *x < 0.0 || *shape <= 0.0 || *scale <= 0.0 { return Err(NUM); }
            if *x == 0.0 {
                return if *cumulative != 0.0 || *shape > 1.0 { finite(0.0) }
                    else if *shape == 1.0 { finite(1.0 / scale) } else { Err(NUM) };
            }
            if *shape > 10_000.0 || *shape < 1e-200 { return Err(Fail::Unsupported); }
            let ratio = x / scale;
            if ratio.is_infinite() { return finite(if *cumulative != 0.0 { 1.0 } else { 0.0 }); }
            if ratio == 0.0 { return Err(Fail::Unsupported); }
            let log_scale = gamma_log_scale(*shape, ratio);
            return if *cumulative != 0.0 { regularized_gamma(*shape, ratio, log_scale, false).and_then(finite) }
                else { finite((log_scale - ratio.ln() - scale.ln()).exp()) };
        }
        ("EXPON.DIST" | "EXPONDIST", [x, rate, cumulative]) => {
            if *x < 0.0 || *rate <= 0.0 { return Err(NUM); }
            let scaled = x * rate;
            return finite(if *cumulative != 0.0 { -(-scaled).exp_m1() } else { (rate.ln() - scaled).exp() });
        }
        ("WEIBULL.DIST" | "WEIBULL", [x, shape, scale, cumulative]) => {
            if *x < 0.0 || *shape <= 0.0 || *scale <= 0.0 { return Err(NUM); }
            if *x == 0.0 {
                return if *cumulative != 0.0 || *shape > 1.0 { finite(0.0) }
                    else if *shape == 1.0 { finite(1.0 / scale) } else { Err(NUM) };
            }
            let ratio = x / scale;
            let log_ratio = if ratio.is_finite() && ratio > 0.0 { ratio.ln() } else { x.ln() - scale.ln() };
            let power = (shape * log_ratio).exp();
            if !power.is_finite() { return finite(if *cumulative != 0.0 { 1.0 } else { 0.0 }); }
            return finite(if *cumulative != 0.0 { -(-power).exp_m1() } else { (shape.ln() - scale.ln() + (shape - 1.0) * log_ratio - power).exp() });
        }
        _ => (),
    }
    let (value, mean, deviation, cumulative, inverse, logarithmic) = match (name, values) {
        ("NORM.DIST" | "NORMDIST", [x, mean, deviation, cumulative]) => (*x, *mean, *deviation, *cumulative != 0.0, false, false),
        ("NORM.S.DIST", [x, cumulative]) => (*x, 0.0, 1.0, *cumulative != 0.0, false, false),
        ("NORMSDIST", [x]) => (*x, 0.0, 1.0, true, false, false),
        ("NORM.INV" | "NORMINV", [p, mean, deviation]) => (*p, *mean, *deviation, true, true, false),
        ("NORM.S.INV" | "NORMSINV", [p]) => (*p, 0.0, 1.0, true, true, false),
        ("LOGNORM.DIST", [x, mean, deviation, cumulative]) => (*x, *mean, *deviation, *cumulative != 0.0, false, true),
        ("LOGNORMDIST", [x, mean, deviation]) => (*x, *mean, *deviation, true, false, true),
        ("LOGNORM.INV" | "LOGINV", [p, mean, deviation]) => (*p, *mean, *deviation, true, true, true),
        _ => return Err(VALUE),
    };
    if deviation <= 0.0 || inverse && !(0.0 < value && value < 1.0) || logarithmic && !inverse && value <= 0.0 { return Err(NUM); }
    if inverse {
        let normal = normal_inverse(value);
        let result = normal.mul_add(deviation, mean);
        return finite(if logarithmic { result.exp() } else { result });
    }
    let input = if logarithmic { value.ln() } else { value };
    let delta = input - mean;
    let z = if delta.is_finite() { delta / deviation } else { input / deviation - mean / deviation };
    if cumulative { return finite(normal_cdf(z)); }
    let log_density = -0.5 * z * z - deviation.ln() - 0.91893853320467274178;
    finite((if logarithmic { log_density - value.ln() } else { log_density }).exp())
}

fn binomial_distribution(name: &str, values: &[f64]) -> Eval<Val> {
    match (name, values) {
        ("BINOM.DIST" | "BINOMDIST", [successes, trials, probability, cumulative]) => {
            let (successes, trials) = (successes.trunc(), trials.trunc());
            if trials < 0.0 || successes < 0.0 || successes > trials || !(0.0..=1.0).contains(probability) { return Err(NUM); }
            if *probability == 0.0 { return finite(if *cumulative != 0.0 || successes == 0.0 { 1.0 } else { 0.0 }); }
            if *probability == 1.0 { return finite(if successes == trials { 1.0 } else { 0.0 }); }
            if trials > 100.0 { return Err(Fail::Unsupported); }
            let (successes, trials) = (successes as u32, trials as u32);
            if *cumulative != 0.0 { binomial_cdf(trials, successes, *probability, false).and_then(finite) }
            else { finite(binomial_log_mass(trials, successes, *probability).exp()) }
        }
        ("BINOM.DIST.RANGE", [trials, probability, low]) => binomial_range(*trials, *probability, *low, *low),
        ("BINOM.DIST.RANGE", [trials, probability, low, high]) => binomial_range(*trials, *probability, *low, *high),
        ("BINOM.INV" | "CRITBINOM", [trials, probability, alpha]) => binomial_inverse(*trials, *probability, *alpha).and_then(finite),
        _ => Err(VALUE),
    }
}

fn binomial_log_mass(trials: u32, successes: u32, probability: f64) -> f64 {
    let (n, k) = (f64::from(trials), f64::from(successes));
    -(n + 1.0).ln() - log_beta(k + 1.0, n - k + 1.0) + k * probability.ln() + (n - k) * (-probability).ln_1p()
}

fn binomial_cdf(trials: u32, successes: u32, probability: f64, upper: bool) -> Eval<f64> {
    if successes == trials { return Ok(if upper { 0.0 } else { 1.0 }); }
    let (n, k) = (f64::from(trials), f64::from(successes));
    if upper { regularized_beta(probability, k + 1.0, n - k) }
    else if k + 1.0 > n * probability { Ok(1.0 - regularized_beta(probability, k + 1.0, n - k)?) }
    else { regularized_beta(1.0 - probability, n - k, k + 1.0) }
}

fn binomial_range(trials: f64, probability: f64, low: f64, high: f64) -> Eval<Val> {
    let (trials, low, high) = (trials.trunc(), low.trunc(), high.trunc());
    if trials < 0.0 || low < 0.0 || high < 0.0 || low > trials || high > trials || !(0.0..=1.0).contains(&probability) { return Err(NUM); }
    if low > high { return finite(0.0); }
    if probability == 0.0 { return finite(if low == 0.0 { 1.0 } else { 0.0 }); }
    if probability == 1.0 { return finite(if high == trials { 1.0 } else { 0.0 }); }
    if trials > 100.0 { return Err(Fail::Unsupported); }
    let (n, low, high) = (trials as u32, low as u32, high as u32);
    let anchor = (((n + 1) as f64 * probability).floor() as u32).clamp(low, high);
    let mut total = 1.0; let mut weight = 1.0;
    for k in anchor..high { weight *= f64::from(n - k) / f64::from(k + 1) * (probability / (1.0 - probability)); total += weight; }
    weight = 1.0;
    for k in (low + 1..=anchor).rev() { weight *= f64::from(k) / f64::from(n - k + 1) * ((1.0 - probability) / probability); total += weight; }
    finite((binomial_log_mass(n, anchor, probability) + total.ln()).exp())
}

fn binomial_inverse(trials: f64, probability: f64, alpha: f64) -> Eval<f64> {
    let trials = trials.trunc();
    if trials < 0.0 || !(0.0..=1.0).contains(&probability) || !(0.0 < alpha && alpha < 1.0) { return Err(NUM); }
    if probability == 0.0 { return Ok(0.0); }
    if probability == 1.0 { return Ok(trials); }
    if trials > 100.0 { return Err(Fail::Unsupported); }
    let n = trials as u32;
    if probability == 0.5 {
        let target = (alpha * 2.0_f64.powi(n as i32)).ceil() as u128;
        let mut coefficient = 1u128; let mut total = 0u128;
        for k in 0..=n { total += coefficient; if total >= target { return Ok(f64::from(k)); } if k < n { coefficient = coefficient * u128::from(n - k) / u128::from(k + 1); } }
    }
    let upper = alpha > 0.5; let target = if upper { 1.0 - alpha } else { alpha };
    let (mut low, mut high) = (0u32, n);
    while low < high {
        let middle = low + (high - low) / 2;
        let value = binomial_cdf(n, middle, probability, upper)?;
        if (value - target).abs() <= 8.0 * f64::EPSILON * value.abs().max(target.abs()) { return Err(Fail::Unsupported); }
        let reached = if upper { value < target } else { value > target };
        if reached { high = middle; } else { low = middle + 1; }
    }
    Ok(f64::from(low))
}

fn softplus(x: f64) -> f64 { if x > 0.0 { x + (-x).exp().ln_1p() } else { x.exp().ln_1p() } }

fn fisher_log_coordinates(log_x: f64, first: f64, second: f64) -> (f64, f64, f64) {
    let ratio = log_x + first.ln() - second.ln();
    (-softplus(-ratio), -softplus(ratio), softplus(ratio))
}

fn log_beta_lower(log_x: f64, a: f64, b: f64) -> Eval<f64> {
    if log_x == 0.0 { return Ok(0.0); }
    if log_x < -700.0 { return Ok(a * log_x - a.ln() - log_beta(a, b)); }
    let x = log_x.exp();
    if x == 0.0 { return Ok(f64::NEG_INFINITY); }
    if x >= 1.0 { return Ok(0.0); }
    if x < (a + 1.0) / (a + b + 2.0) { Ok(beta_log_scale(x, a, b) + beta_fraction(a, b, x)?.ln() - a.ln()) }
    else { Ok(regularized_beta(x, a, b)?.ln()) }
}

fn fisher_distribution(name: &str, values: &[f64]) -> Eval<Val> {
    let (value, first, second, mode) = match (name, values) {
        ("F.DIST", [x, first, second, cumulative]) => (*x, *first, *second, if *cumulative != 0.0 { 0 } else { 2 }),
        ("F.DIST.RT" | "FDIST", [x, first, second]) => (*x, *first, *second, 1),
        ("F.INV", [p, first, second]) => (*p, *first, *second, 3),
        ("F.INV.RT" | "FINV", [p, first, second]) => (*p, *first, *second, 4),
        _ => return Err(VALUE),
    };
    if first < 1.0 || second < 1.0 || value < 0.0 || mode == 3 && value >= 1.0 || mode == 4 && (value <= 0.0 || value > 1.0) { return Err(NUM); }
    let (first, second) = (first.floor(), second.floor()); let (a, b) = (first * 0.5, second * 0.5);
    if mode == 3 && value == 0.0 || mode == 4 && value == 1.0 { return finite(0.0); }
    if mode < 3 && value == 0.0 { return match mode { 0 => finite(0.0), 1 => finite(1.0), _ if a < 1.0 => Err(NUM), _ if a == 1.0 => finite(1.0), _ => finite(0.0) }; }
    if a > 100.0 || b > 100.0 { return Err(Fail::Unsupported); }
    if mode >= 3 { return fisher_inverse(value, first, second, mode == 4).and_then(finite); }
    let log_x = value.ln(); let (log_z, log_q, _) = fisher_log_coordinates(log_x, first, second);
    match mode {
        0 => finite(log_beta_lower(log_z, a, b)?.exp()),
        1 => finite(log_beta_lower(log_q, b, a)?.exp()),
        _ => {
            let z = log_z.exp();
            let log_scale = if z > 0.0 && z < 1.0 { beta_log_scale(z, a, b) } else { a * log_z + b * log_q - log_beta(a, b) };
            finite((log_scale - log_x).exp())
        }
    }
}

fn fisher_inverse(probability: f64, first: f64, second: f64, right_tail: bool) -> Eval<f64> {
    let upper = if right_tail { probability <= 0.5 } else { probability > 0.5 };
    let target = match (right_tail, upper) { (true, true) | (false, false) => probability, _ => 1.0 - probability };
    let log_target = target.ln(); let (a, b) = (first * 0.5, second * 0.5);
    let max_log = f64::MAX.ln();
    if upper { let (_, log_q, _) = fisher_log_coordinates(max_log, first, second); if log_beta_lower(log_q, b, a)? > log_target { return Err(NUM); } }
    let (mut low, mut high) = (-746.0_f64, max_log);
    for _ in 0..64 {
        let middle = low + (high - low) * 0.5; let (log_z, log_q, _) = fisher_log_coordinates(middle, first, second);
        let below = if upper { log_beta_lower(log_q, b, a)? > log_target } else { log_beta_lower(log_z, a, b)? < log_target };
        if below { low = middle; } else { high = middle; }
    }
    Ok((low + (high - low) * 0.5).exp())
}

fn student_distribution(name: &str, values: &[f64]) -> Eval<Val> {
    let (x, degrees, mode) = match (name, values) {
        ("T.DIST", [x, degrees, cumulative]) => (*x, *degrees, if *cumulative != 0.0 { 0 } else { 3 }),
        ("T.DIST.RT", [x, degrees]) => (*x, *degrees, 1),
        ("T.DIST.2T", [x, degrees]) => (*x, *degrees, 2),
        ("TDIST", [x, degrees, tails]) if tails.trunc() == 1.0 => (*x, *degrees, 1),
        ("TDIST", [x, degrees, tails]) if tails.trunc() == 2.0 => (*x, *degrees, 2),
        ("TDIST", [_, _, _]) => return Err(NUM),
        _ => return Err(VALUE),
    };
    if degrees < 1.0 || x < 0.0 && (name == "T.DIST.2T" || name == "TDIST") { return Err(NUM); }
    let degrees = degrees.floor();
    if x == 0.0 && mode != 3 { return finite(if mode == 2 { 1.0 } else { 0.5 }); }
    let shape = degrees * 0.5;
    if shape > 100.0 { return Err(Fail::Unsupported); }
    let scaled = x.abs() / degrees.sqrt(); let square = scaled * scaled;
    let log_denominator = if square.is_finite() { square.ln_1p() } else { 2.0 * scaled.ln() };
    if mode == 3 { return finite((-0.5 * degrees.ln() - log_beta(shape, 0.5) - (shape + 0.5) * log_denominator).exp()); }
    let tail = student_tail(x.abs(), degrees)?;
    finite(match mode { 0 => if x < 0.0 { tail } else { 1.0 - tail }, 1 => if x < 0.0 { 1.0 - tail } else { tail }, _ => 2.0 * tail })
}

fn student_tail(x: f64, degrees: f64) -> Eval<f64> {
    let shape = degrees * 0.5; let scaled = x / degrees.sqrt(); let square = scaled * scaled;
    let log_denominator = if square.is_finite() { square.ln_1p() } else { 2.0 * scaled.ln() };
    if log_denominator > 700.0 { return Ok((-std::f64::consts::LN_2 - shape * log_denominator - shape.ln() - log_beta(shape, 0.5)).exp()); }
    if square.is_finite() && square / (1.0 + square) < 1.5 / (shape + 2.5) {
        let z = square / (1.0 + square);
        Ok(0.5 * (1.0 - regularized_beta(z, 0.5, shape)?))
    } else {
        let z = (-log_denominator).exp();
        Ok(0.5 * regularized_beta(z, shape, 0.5)?)
    }
}

fn student_log_tail(x: f64, degrees: f64) -> Eval<f64> {
    let shape = degrees * 0.5; let scaled = x / degrees.sqrt(); let square = scaled * scaled;
    let log_denominator = if square.is_finite() { square.ln_1p() } else { 2.0 * scaled.ln() };
    if log_denominator > 700.0 { return Ok(-std::f64::consts::LN_2 - shape * log_denominator - shape.ln() - log_beta(shape, 0.5)); }
    let z = (-log_denominator).exp();
    if z < (shape + 1.0) / (shape + 2.5) {
        Ok(-std::f64::consts::LN_2 + beta_log_scale(z, shape, 0.5) + beta_fraction(shape, 0.5, z)?.ln() - shape.ln())
    } else { Ok(student_tail(x, degrees)?.ln()) }
}

fn student_inverse(probability: f64, degrees: f64, two_tail: bool) -> Eval<f64> {
    if degrees < 1.0 || probability <= 0.0 || if two_tail { probability > 1.0 } else { probability >= 1.0 } { return Err(NUM); }
    let degrees = degrees.floor(); let shape = degrees * 0.5;
    if shape > 100.0 { return Err(Fail::Unsupported); }
    let delta = if two_tail { (1.0 - probability) * 0.5 } else { (probability - 0.5).abs() };
    if delta == 0.0 { return Ok(0.0); }
    let target = if two_tail { probability * 0.5 } else if probability < 0.5 { probability } else { 1.0 - probability };
    let log_target = if two_tail { probability.ln() - std::f64::consts::LN_2 } else { target.ln() };
    let magnitude = if delta < 0.01 {
        let density = (-0.5 * degrees.ln() - log_beta(shape, 0.5)).exp();
        let (mut low, mut high) = (0.0, 4.0 * delta / density);
        for _ in 0..64 {
            let middle = low + (high - low) * 0.5;
            let scaled = middle / degrees.sqrt(); let square = scaled * scaled;
            let central = 0.5 * regularized_beta(square / (1.0 + square), 0.5, shape)?;
            if central < delta { low = middle; } else { high = middle; }
        }
        low + (high - low) * 0.5
    } else {
        if student_log_tail(f64::MAX, degrees)? > log_target { return Err(NUM); }
        let (mut low, mut high) = (0.0_f64, f64::MAX.asinh());
        for _ in 0..64 {
            let middle = low + (high - low) * 0.5;
            if student_log_tail(middle.sinh(), degrees)? > log_target { low = middle; } else { high = middle; }
        }
        (low + (high - low) * 0.5).sinh()
    };
    Ok(if !two_tail && probability < 0.5 { -magnitude } else { magnitude })
}

fn normal_inverse_lower_log(log_target: f64) -> f64 {
    let (mut low, mut high) = (-40.0_f64, 0.0_f64);
    for _ in 0..128 {
        let middle = low + (high - low) * 0.5; let x = middle.abs() * std::f64::consts::FRAC_1_SQRT_2;
        let logarithm = if x >= 1.0 { -x * x + tail_ratio(x).ln() - std::f64::consts::LN_2 } else { normal_cdf(middle).ln() };
        if logarithm < log_target { low = middle; } else { high = middle; }
    }
    low + (high - low) * 0.5
}

fn confidence_interval(name: &str, alpha: f64, deviation: f64, size: f64) -> Eval<Val> {
    if alpha <= 0.0 || alpha >= 1.0 || deviation <= 0.0 || size < 1.0 { return Err(NUM); }
    let size = size.floor();
    let quantile = if name == "CONFIDENCE.T" {
        if size == 1.0 { return Err(super::DIV0); }
        student_inverse(alpha, size - 1.0, true)?
    } else if alpha < f64::MIN_POSITIVE * 2.0 { -normal_inverse_lower_log(alpha.ln() - std::f64::consts::LN_2) }
        else { -normal_inverse(alpha * 0.5) };
    let product = quantile * deviation;
    finite(if product.is_finite() { product / size.sqrt() } else { quantile * (deviation / size.sqrt()) })
}

/// 📉️ Computes a two-sided Student probability without rounding fractional degrees of freedom.
pub(super) fn student_two_tail_raw(statistic: f64, degrees: f64) -> Eval<f64> {
    if !(1.0..=200.0).contains(&degrees) || !statistic.is_finite() { return Err(Fail::Unsupported); }
    Ok((2.0 * student_tail(statistic.abs(), degrees)?).min(1.0))
}

/// 📉️ Computes the two-sided F probability from a log variance ratio.
pub(super) fn fisher_two_tail_raw(log_ratio: f64, first: f64, second: f64) -> Eval<f64> {
    if !(1.0..=200.0).contains(&first) || !(1.0..=200.0).contains(&second) || !log_ratio.is_finite() { return Err(Fail::Unsupported); }
    let (a, b) = (first * 0.5, second * 0.5);
    let (log_z, log_q, _) = fisher_log_coordinates(log_ratio, first, second);
    Ok((2.0 * log_beta_lower(log_z, a, b)?.exp().min(log_beta_lower(log_q, b, a)?.exp())).min(1.0))
}

fn beta_distribution(name: &str, values: &[f64]) -> Eval<Val> {
    let inverse = matches!(name, "BETA.INV" | "BETAINV");
    let modern = name == "BETA.DIST";
    if values.len() < if modern { 4 } else { 3 } || values.len() > if modern { 6 } else { 5 } { return Err(VALUE); }
    let (value, a, b) = (values[0], values[1], values[2]);
    let offset = if modern { 4 } else { 3 };
    let lower = values.get(offset).copied().unwrap_or(0.0);
    let upper = values.get(offset + 1).copied().unwrap_or(1.0);
    if a <= 0.0 || b <= 0.0 || lower >= upper { return Err(NUM); }
    if inverse && !(0.0 < value && value <= 1.0) || !inverse && !(lower..=upper).contains(&value) { return Err(NUM); }
    let width = upper - lower;
    if !width.is_finite() { return Err(Fail::Unsupported); }
    if inverse && value == 1.0 { return finite(upper); }
    if !(0.05..=100.0).contains(&a) || !(0.05..=100.0).contains(&b) { return Err(Fail::Unsupported); }
    if inverse { return finite(beta_inverse(value, a, b)?.mul_add(width, lower)); }
    let x = if value - lower <= upper - value { (value - lower) / width } else { 1.0 - (upper - value) / width };
    let cumulative = !modern || values[3] != 0.0;
    if x == 0.0 || x == 1.0 {
        if cumulative { return finite(x); }
        let (shape, other) = if x == 0.0 { (a, b) } else { (b, a) };
        return if shape < 1.0 { Err(NUM) } else if shape == 1.0 { finite(other / width) } else { finite(0.0) };
    }
    if cumulative { regularized_beta(x, a, b).and_then(finite) }
    else { finite((beta_log_scale(x, a, b) - x.ln() - (-x).ln_1p() - width.ln()).exp()) }
}

fn stirling_correction(x: f64) -> f64 {
    let inverse = 1.0 / x; let square = inverse * inverse;
    inverse * (1.0 / 12.0 + square * (-1.0 / 360.0 + square * (1.0 / 1260.0 + square * (-1.0 / 1680.0 + square / 1188.0))))
}

fn log_beta(a: f64, b: f64) -> f64 {
    let (small, large) = if a < b { (a, b) } else { (b, a) };
    if small >= 16.0 {
        let total = a + b;
        return -(a - 0.5) * (b / a).ln_1p() - (b - 0.5) * (a / b).ln_1p() - 0.5 * total.ln() + 0.9189385332046727 + stirling_correction(a) + stirling_correction(b) - stirling_correction(total);
    }
    if large >= 16.0 {
        let total = large + small;
        return log_gamma_positive(small) - (large - 0.5) * (small / large).ln_1p() - small * total.ln() + small + stirling_correction(large) - stirling_correction(total);
    }
    log_gamma_positive(a) + log_gamma_positive(b) - log_gamma_positive(a + b)
}

fn log_one_plus_minus(x: f64) -> f64 {
    if x.abs() >= 0.01 { return x.ln_1p() - x; }
    x * x * (-0.5 + x * (1.0 / 3.0 + x * (-0.25 + x * (0.2 + x * (-1.0 / 6.0 + x * (1.0 / 7.0 - x / 8.0))))))
}

fn beta_log_scale(x: f64, a: f64, b: f64) -> f64 {
    if a >= 16.0 && b >= 16.0 {
        let total = a + b; let mean = a / total; let other = b / total; let delta = x - mean;
        let (u, v) = (delta / mean, -delta / other);
        if u.abs() < 0.1 && v.abs() < 0.1 {
            return a * log_one_plus_minus(u) + b * log_one_plus_minus(v) + 0.5 * (mean.ln() + other.ln() + total.ln()) - 0.9189385332046727 - stirling_correction(a) - stirling_correction(b) + stirling_correction(total);
        }
    }
    a * x.ln() + b * (-x).ln_1p() - log_beta(a, b)
}

fn beta_fraction(a: f64, b: f64, x: f64) -> Eval<f64> {
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut c = 1.0; let mut d = 1.0 - qab * x / qap;
    if d.abs() < 1e-300 { d = 1e-300_f64.copysign(d); }
    d = 1.0 / d; let mut value = d;
    for i in 1..=96 {
        let m = f64::from(i); let twice = 2.0 * m;
        let mut coefficient = m * (b - m) * x / ((qam + twice) * (a + twice));
        d = 1.0 + coefficient * d; if d.abs() < 1e-300 { d = 1e-300_f64.copysign(d); }
        c = 1.0 + coefficient / c; if c.abs() < 1e-300 { c = 1e-300_f64.copysign(c); }
        d = 1.0 / d; value *= d * c;
        coefficient = -(a + m) * (qab + m) * x / ((a + twice) * (qap + twice));
        d = 1.0 + coefficient * d; if d.abs() < 1e-300 { d = 1e-300_f64.copysign(d); }
        c = 1.0 + coefficient / c; if c.abs() < 1e-300 { c = 1e-300_f64.copysign(c); }
        d = 1.0 / d; let change = d * c; value *= change;
        if (change - 1.0).abs() <= 1e-14 { return Ok(value); }
    }
    Err(Fail::Unsupported)
}

fn regularized_beta(x: f64, a: f64, b: f64) -> Eval<f64> {
    if x <= 0.0 { return Ok(0.0); }
    if x >= 1.0 { return Ok(1.0); }
    let scale = beta_log_scale(x, a, b).exp();
    if x < (a + 1.0) / (a + b + 2.0) { Ok((scale * beta_fraction(a, b, x)? / a).clamp(0.0, 1.0)) }
    else { Ok((1.0 - scale * beta_fraction(b, a, 1.0 - x)? / b).clamp(0.0, 1.0)) }
}

fn beta_inverse(probability: f64, a: f64, b: f64) -> Eval<f64> {
    let reflected = probability > 0.5;
    let (target, a, b) = if reflected { (1.0 - probability, b, a) } else { (probability, a, b) };
    let (mut low, mut high) = (-746.0_f64, 40.0_f64);
    for _ in 0..64 {
        let middle = low + (high - low) * 0.5;
        let x = if middle < 0.0 { let e = middle.exp(); e / (1.0 + e) } else { 1.0 / (1.0 + (-middle).exp()) };
        if regularized_beta(x, a, b)? < target { low = middle; } else { high = middle; }
    }
    let middle = low + (high - low) * 0.5;
    let x = if middle < 0.0 { let e = middle.exp(); e / (1.0 + e) } else { 1.0 / (1.0 + (-middle).exp()) };
    Ok(if reflected { 1.0 - x } else { x })
}

fn chi_square(x: f64, degrees: f64, tail: Option<bool>) -> Eval<Val> {
    if x < 0.0 || degrees < 1.0 || degrees.floor() > 10_000_000_000.0 { return Err(NUM); }
    let shape = degrees.floor() * 0.5;
    if x == 0.0 { return match tail { Some(upper) => finite(if upper { 1.0 } else { 0.0 }), None if shape < 1.0 => Err(NUM), None if shape == 1.0 => finite(0.5), None => finite(0.0) }; }
    if shape > 10_000.0 { return Err(Fail::Unsupported); }
    let ratio = x * 0.5;
    if ratio == 0.0 { return Err(Fail::Unsupported); }
    let log_scale = gamma_log_scale(shape, ratio);
    match tail { Some(upper) => regularized_gamma(shape, ratio, log_scale, upper).and_then(finite), None => finite((log_scale - x.ln()).exp()) }
}

fn log_gamma_positive(x: f64) -> f64 {
    if (x - 1.0).abs() <= 0.125 {
        const C: [f64; 16] = [0.8224670334241132, -0.40068563438653143, 0.27058080842778454, -0.20738555102867398, 0.1695571769974082, -0.1440498967688461, 0.12550966952474305, -0.11133426586956469, 0.1000994575127818, -0.09095401714582904, 0.083353840546109, -0.0769325164113522, 0.07143294629536134, -0.06666870588242047, 0.06250095514121304, -0.05882397865868458];
        let z = x - 1.0;
        return z * (-0.5772156649015329 + z * C.iter().rev().fold(0.0, |sum, coefficient| coefficient + z * sum));
    }
    if x < 0.5 { return log_gamma_positive(1.0 + x) - x.ln(); }
    const COEFFICIENTS: [f64; 9] = [0.9999999999998099, 676.5203681218851, -1259.1392167224028, 771.3234287776531, -176.6150291621406, 12.507343278686905, -0.13857109526572012, 9.984369578019572e-6, 1.5056327351493116e-7];
    let z = x - 1.0;
    let mut sum = COEFFICIENTS[0];
    for (index, coefficient) in COEFFICIENTS.iter().enumerate().skip(1) { sum += coefficient / (z + index as f64); }
    let t = z + 7.5;
    0.9189385332046727 + (z + 0.5) * t.ln() - t + sum.ln()
}

fn log_gamma_signed(x: f64) -> (f64, f64) {
    if x > 0.0 { return (log_gamma_positive(x), 1.0); }
    let fraction = x.fract();
    let sine = (std::f64::consts::PI * fraction).sin() * if x.trunc() % 2.0 == 0.0 { 1.0 } else { -1.0 };
    (std::f64::consts::PI.ln() - sine.abs().ln() - log_gamma_positive(1.0 - x), sine)
}

fn gamma_log_scale(shape: f64, x: f64) -> f64 {
    if shape < 16.0 { return shape * x.ln() - x - log_gamma_positive(shape); }
    let u = (x - shape) / shape;
    let log_difference = if x < shape * 0.5 {
        let ratio = x / shape;
        let logarithm = if ratio > 0.0 { ratio.ln() } else { x.ln() - shape.ln() };
        logarithm + 1.0 - ratio
    } else if u.abs() < 0.1 {
        let mut term = -u * u * 0.5; let mut sum = term;
        for n in 3..=32 { term *= -u * (n - 1) as f64 / n as f64; sum += term; }
        sum
    } else { u.ln_1p() - u };
    let inverse = 1.0 / shape; let square = inverse * inverse;
    let correction = inverse * (1.0 / 12.0 + square * (-1.0 / 360.0 + square * (1.0 / 1260.0 + square * (-1.0 / 1680.0 + square / 1188.0))));
    shape * log_difference + 0.5 * shape.ln() - 0.9189385332046727 - correction
}

fn gamma_tail_log(shape: f64, x: f64, log_scale: f64, limit: u32) -> Eval<(f64, bool)> {
    const EPSILON: f64 = 1e-15;
    if x > 1e300 { return Ok((f64::NEG_INFINITY, true)); }
    if x < shape + 1.0 {
        let mut term = 1.0 / shape; let mut sum = term; let mut position = shape;
        for _ in 0..limit {
            position += 1.0; term *= x / position; sum += term;
            if term.abs() <= sum.abs() * EPSILON { return Ok(((log_scale + sum.ln()).min(0.0), false)); }
        }
    } else {
        let mut b = x + 1.0 - shape; let mut c = 1e300; let mut d = 1.0 / b; let mut h = d;
        for i in 1..=limit {
            let n = f64::from(i); let coefficient = -n * (n - shape); b += 2.0;
            d = coefficient * d + b; if d.abs() < 1e-300 { d = 1e-300_f64.copysign(d); }
            c = b + coefficient / c; if c.abs() < 1e-300 { c = 1e-300_f64.copysign(c); }
            d = 1.0 / d; let change = d * c; h *= change;
            if (change - 1.0).abs() <= EPSILON { return Ok(((log_scale + h.ln()).min(0.0), true)); }
        }
    }
    Err(Fail::Unsupported)
}

fn log_complement(log_value: f64) -> f64 {
    if log_value < -std::f64::consts::LN_2 { (-log_value.exp()).ln_1p() } else { (-log_value.exp_m1()).ln() }
}

fn regularized_gamma(shape: f64, x: f64, log_scale: f64, upper: bool) -> Eval<f64> {
    let (tail, computed_upper) = gamma_tail_log(shape, x, log_scale, 2048)?;
    Ok(if upper == computed_upper { tail.exp() } else { -tail.exp_m1() })
}

fn gamma_inverse_log_tail(shape: f64, log_x: f64, upper: bool) -> Eval<f64> {
    if log_x < -700.0 {
        let lower = shape * log_x - log_gamma_positive(shape + 1.0);
        return Ok(if upper { log_complement(lower) } else { lower });
    }
    let x = log_x.exp();
    let (tail, computed_upper) = gamma_tail_log(shape, x, gamma_log_scale(shape, x), 96)?;
    Ok(if upper == computed_upper { tail } else { log_complement(tail) })
}

fn gamma_inverse(probability: f64, shape: f64, scale: f64, right_tail: bool) -> Eval<f64> {
    if shape <= 0.0 || scale <= 0.0 || probability < 0.0 || probability > 1.0 || right_tail && probability == 0.0 || !right_tail && probability == 1.0 { return Err(NUM); }
    if right_tail && probability == 1.0 || !right_tail && probability == 0.0 { return Ok(0.0); }
    if !(0.05..=30.0).contains(&shape) { return Err(Fail::Unsupported); }
    let upper = if right_tail { probability <= 0.5 } else { probability > 0.5 };
    let target = match (right_tail, upper) { (true, true) | (false, false) => probability, _ => 1.0 - probability };
    let log_target = target.ln(); let (mut low, mut high) = (-15_000.0_f64, 10_000.0_f64.ln());
    for _ in 0..64 {
        let middle = low + (high - low) * 0.5;
        let tail = gamma_inverse_log_tail(shape, middle, upper)?;
        let below = if upper { tail > log_target } else { tail < log_target };
        if below { low = middle; } else { high = middle; }
    }
    let answer = (low + (high - low) * 0.5 + scale.ln()).exp();
    if answer.is_finite() { Ok(answer) } else { Err(NUM) }
}

fn chi_inverse(probability: f64, degrees: f64, right_tail: bool) -> Eval<f64> {
    if degrees < 1.0 || degrees.floor() > 10_000_000_000.0 { return Err(NUM); }
    gamma_inverse(probability, degrees.floor() * 0.5, 2.0, right_tail)
}

fn negative_binomial(failures: f64, successes: f64, probability: f64, cumulative: bool) -> Eval<f64> {
    let (failures, successes) = (failures.trunc(), successes.trunc());
    if failures < 0.0 || successes < 1.0 || !(0.0 < probability && probability <= 1.0) { return Err(NUM); }
    if probability == 1.0 { return Ok(if cumulative || failures == 0.0 { 1.0 } else { 0.0 }); }
    if successes > 100.0 || failures >= 100.0 { return Err(Fail::Unsupported); }
    if cumulative { regularized_beta(probability, successes, failures + 1.0) }
    else { Ok((-(successes + failures).ln() - log_beta(successes, failures + 1.0) + successes * probability.ln() + failures * (-probability).ln_1p()).exp()) }
}

pub(super) fn error_function(name: &str, values: &[f64]) -> Eval<Val> {
    match (name, values) {
        ("ERF" | "ERF.PRECISE", [x]) => finite(erf_value(*x)),
        ("ERF", [lower, upper]) => finite(erf_between(*lower, *upper)),
        ("ERFC" | "ERFC.PRECISE", [x]) => finite(erfc_value(*x)),
        ("PHI", [x]) => finite((-0.5 * x * x).exp() * 0.3989422804014327),
        ("GAUSS", [x]) => { let z = x * std::f64::consts::FRAC_1_SQRT_2; finite(0.5 * erf_value(z)) }
        _ => Err(VALUE),
    }
}

fn erfc_value(x: f64) -> f64 {
    if x < 0.0 { return 2.0 - erfc_value(-x); }
    if x < 1.0 { return 1.0 - small_erf(x); }
    if x > 27.3 { return 0.0; }
    (-x * x).exp() * tail_ratio(x)
}

fn erf_value(x: f64) -> f64 {
    let magnitude = x.abs();
    let value = if magnitude < 1.0 { small_erf(magnitude) } else { 1.0 - erfc_value(magnitude) };
    value.copysign(x)
}

fn erf_between(lower: f64, upper: f64) -> f64 {
    let width = upper - lower; let maximum = lower.abs().max(upper.abs());
    if maximum < 27.0 && width.abs() * (1.0 + maximum) < 0.01 {
        let middle = lower + width * 0.5; let offset = width * (0.5 * 0.7745966692414834);
        let average = (5.0 * (-(middle - offset).powi(2)).exp() + 8.0 * (-middle.powi(2)).exp() + 5.0 * (-(middle + offset).powi(2)).exp()) / 18.0;
        return 1.1283791670955126 * width * average;
    }
    if lower >= 1.0 && upper >= 1.0 { erfc_value(lower) - erfc_value(upper) }
    else if lower <= -1.0 && upper <= -1.0 { erfc_value(-upper) - erfc_value(-lower) }
    else { erf_value(upper) - erf_value(lower) }
}

fn polynomial(x: f64, coefficients: &[f64]) -> f64 { coefficients.iter().skip(1).fold(coefficients[0], |value, coefficient| value * x + coefficient) }
fn polynomial_one(x: f64, coefficients: &[f64]) -> f64 { coefficients.iter().skip(1).fold(x + coefficients[0], |value, coefficient| value * x + coefficient) }

fn small_erf(x: f64) -> f64 {
    const T: [f64; 5] = [9.604973739870516e0, 9.002601972038427e1, 2.232005345946843e3, 7.003325141128051e3, 5.55923013010395e4];
    const U: [f64; 5] = [3.356171416475031e1, 5.213579497801527e2, 4.594323829709801e3, 2.2629000061389093e4, 4.926739426086359e4];
    let z = x * x;
    x * polynomial(z, &T) / polynomial_one(z, &U)
}

fn tail_ratio(x: f64) -> f64 {
    const P: [f64; 9] = [2.461969814735305e-10, 5.641895648310688e-1, 7.463210564422699e0, 4.863719709856814e1, 1.965208329560771e2, 5.264451949954773e2, 9.345285271719576e2, 1.027551886895157e3, 5.575353353693993e2];
    const Q: [f64; 8] = [1.32281951154745e1, 8.670721408859897e1, 3.5493777888781989e2, 9.757085017432055e2, 1.8239091668790974e3, 2.24633760818711e3, 1.6566630919416135e3, 5.575353408177277e2];
    const R: [f64; 6] = [5.641895835477551e-1, 1.275366707599781e0, 5.019050422511805e0, 6.160210979930536e0, 7.409742699504489e0, 2.9788666537210024e0];
    const S: [f64; 6] = [2.2605286322011726e0, 9.396035249380015e0, 1.2048953980809666e1, 1.708144507475659e1, 9.608968090632859e0, 3.369076451000815e0];
    if x < 8.0 { polynomial(x, &P) / polynomial_one(x, &Q) } else { polynomial(x, &R) / polynomial_one(x, &S) }
}

fn normal_cdf(value: f64) -> f64 {
    let x = value.abs() * std::f64::consts::FRAC_1_SQRT_2;
    if x < 1.0 { return 0.5 + 0.5 * small_erf(x).copysign(value); }
    if x > 27.3 { return if value.is_sign_negative() { 0.0 } else { 1.0 }; }
    let tail = 0.5 * (-x * x).exp() * tail_ratio(x);
    if value.is_sign_negative() { tail } else { 1.0 - tail }
}

fn normal_inverse(probability: f64) -> f64 {
    if probability == 0.5 { return 0.0; }
    let reflected = probability > 0.5;
    let target = if reflected { 1.0 - probability } else { probability };
    let (mut low, mut high) = (-40.0_f64, 0.0_f64);
    for _ in 0..128 {
        let mid = low + (high - low) * 0.5;
        let x = mid.abs() * std::f64::consts::FRAC_1_SQRT_2;
        let below = if target > 0.2 && x < 1.0 { -0.5 * small_erf(x) < target - 0.5 }
            else if target < 1e-100 && x >= 1.0 { -x * x + tail_ratio(x).ln() - std::f64::consts::LN_2 < target.ln() }
            else { normal_cdf(mid) < target };
        if below { low = mid; } else { high = mid; }
    }
    let result = low + (high - low) * 0.5;
    if reflected { -result } else { result }
}
