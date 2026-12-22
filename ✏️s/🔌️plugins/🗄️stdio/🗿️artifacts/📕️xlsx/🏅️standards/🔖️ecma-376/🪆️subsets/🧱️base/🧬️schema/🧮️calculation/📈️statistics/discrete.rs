//! 🪙️ Computes bounded finite-population worksheet probabilities.

use super::super::{finite, Calc, Eval, Expr, Fail, Val, NUM, VALUE};

const MAX_SUPPORT: u64 = 8192;
const EXACT_COUNTS: f64 = 9_007_199_254_740_992.0;

struct Hypergeometric {
    draws: u64,
    successes: u64,
    population: u64,
}

impl Hypergeometric {
    fn lower(&self) -> u64 { self.draws.saturating_sub(self.population - self.successes) }
    fn upper(&self) -> u64 { self.draws.min(self.successes) }

    fn mode(&self) -> u64 {
        let mode = (u128::from(self.draws + 1) * u128::from(self.successes + 1) / u128::from(self.population + 2)) as u64;
        mode.clamp(self.lower(), self.upper())
    }

    fn rising_weight(&self, x: u64) -> f64 {
        let failures = self.population - self.successes - (self.draws - x);
        ((self.successes - x) as f64 / (x + 1) as f64) * ((self.draws - x) as f64 / (failures + 1) as f64)
    }

    fn falling_weight(&self, x: u64) -> f64 {
        let failures = self.population - self.successes - (self.draws - x);
        (x as f64 / (self.successes - x + 1) as f64) * (failures as f64 / (self.draws - x + 1) as f64)
    }

    fn probability(&self, outcome: u64, cumulative: bool) -> f64 {
        let include = |position| if cumulative { position <= outcome } else { position == outcome };
        let mode = self.mode();
        let mut total = 1.0;
        let mut selected = f64::from(u8::from(include(mode)));
        let mut weight = 1.0;
        for x in (self.lower() + 1..=mode).rev() {
            weight *= self.falling_weight(x);
            if weight == 0.0 { break; }
            total += weight;
            if include(x - 1) { selected += weight; }
        }
        let mut weight = 1.0;
        for x in mode..self.upper() {
            weight *= self.rising_weight(x);
            if weight == 0.0 { break; }
            total += weight;
            if include(x + 1) { selected += weight; }
        }
        selected / total
    }
}

impl Calc<'_> {
    pub(in super::super) fn hypergeometric(&self, home: usize, name: &str, arguments: &[Option<Expr>]) -> Eval<Val> {
        let modern = name == "HYPGEOM.DIST";
        if arguments.len() != if modern { 5 } else { 4 } { return Err(VALUE); }
        let count = |index| {
            let value = self.argument(home, arguments, index)?.number()?.trunc();
            if value < 0.0 { return Err(NUM); }
            if value >= EXACT_COUNTS { return Err(Fail::Unsupported); }
            Ok(value as u64)
        };
        let (outcome, draws, successes, population) = (count(0)?, count(1)?, count(2)?, count(3)?);
        if draws == 0 || successes == 0 || draws > population || successes > population { return Err(NUM); }
        let distribution = Hypergeometric { draws, successes, population };
        let (lower, upper) = (distribution.lower(), distribution.upper());
        if !(lower..=upper).contains(&outcome) { return Err(NUM); }
        let cumulative = modern && self.argument(home, arguments, 4)?.boolean()?;
        if cumulative && outcome == upper || lower == upper { return finite(1.0); }
        let support = upper - lower + 1;
        if support > MAX_SUPPORT { return Err(Fail::Unsupported); }
        self.spend(2 * support as usize)?;
        finite(distribution.probability(outcome, cumulative))
    }
}
