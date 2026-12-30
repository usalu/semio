//! 📇️ Verification catalogue of EN 1992: the case input, the outcome of one verification and the registry that maps every catalogue id (M-01 … FA-14) to its evaluator. See [`super`].

use super::*;
use std::collections::BTreeMap;

pub use semio_s_plugin_norm_compliance::{german_number, Refusal};

/// ⚠️ Result of one evaluator: its outcomes or the [`Refusal`] that says why it has none.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🕳️ The refusal of a case in which the inputs `keys` are not entered.
pub fn not_entered(keys: &[&str]) -> Refusal {
    if let [key] = keys { Refusal::missing(key) } else { Refusal::missing_all(keys) }
}

thread_local! {
    static FALLBACKS: std::cell::RefCell<BTreeMap<String, String>> = const { std::cell::RefCell::new(BTreeMap::new()) };
}

/// 🕳️ Runs `evaluate` and returns its value with the optional inputs it read without an entry, each with the fallback value it used (empty for an unbounded one).
pub fn record_fallbacks<T>(evaluate: impl FnOnce() -> T) -> (T, BTreeMap<String, String>) {
    let outer = FALLBACKS.with(|read| read.take());
    let value = evaluate();
    (value, FALLBACKS.with(|read| read.replace(outer)))
}

fn note_fallback(key: &str, value: String) {
    FALLBACKS.with(|read| read.borrow_mut().insert(key.into(), value));
}

/// 🧾 Inputs of one catalogue verification in N, mm and N/mm²; keys are listed in [`Entry::inputs`].
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
    pub list: BTreeMap<String, Vec<f64>>,
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self {
        Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new(), list: BTreeMap::new() }
    }
    pub fn with_n(mut self, key: &str, value: f64) -> Self {
        self.num.insert(key.into(), value);
        self
    }
    pub fn with_s(mut self, key: &str, value: &str) -> Self {
        self.text.insert(key.into(), value.into());
        self
    }
    pub fn with_l(mut self, key: &str, value: &[f64]) -> Self {
        self.list.insert(key.into(), value.to_vec());
        self
    }
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        self.num.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }
    pub fn pos(&self, key: &str) -> Result<f64, Refusal> {
        let v = self.n(key)?;
        if v > 0.0 { Ok(v) } else { Err(Refusal::out_of_range(key, (std::ops::Bound::Excluded(0.0), std::ops::Bound::Unbounded))) }
    }
    pub fn opt(&self, key: &str) -> Option<f64> {
        self.num.get(key).copied()
    }
    /// 🕳️ The input `key`; `None` is noted as an input that is not entered, for a term that the clause replaces as a whole.
    pub fn noted(&self, key: &str) -> Option<f64> {
        self.opt(key).or_else(|| {
            note_fallback(key, String::new());
            None
        })
    }
    pub fn o(&self, key: &str, default: f64) -> f64 {
        self.opt(key).unwrap_or_else(|| {
            note_fallback(key, if default.abs() < 1.0e8 { default.to_string() } else { String::new() });
            default
        })
    }
    pub fn s(&self, key: &str) -> Result<&str, Refusal> {
        self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
    pub fn so<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.text.get(key).map(String::as_str).unwrap_or_else(|| {
            note_fallback(key, default.into());
            default
        })
    }
    /// 🚨 Whether the text input `situation` asks for the accidental resistance factors.
    pub fn is_accidental(&self) -> bool {
        self.so("situation", "persistent") == "accidental"
    }
    pub fn l(&self, key: &str) -> Result<&[f64], Refusal> {
        self.list.get(key).map(Vec::as_slice).ok_or_else(|| Refusal::missing(key))
    }
    /// 🕳️ The list input `key`, or `default` noted as an input that is not entered.
    pub fn lo(&self, key: &str, default: Vec<f64>) -> Vec<f64> {
        self.list.get(key).cloned().unwrap_or_else(|| {
            note_fallback(key, String::new());
            default
        })
    }
    /// 🤝 Whether an additional check has begun, that is one of its own inputs `first` is entered; then each missing one of `first` and `rest` is noted as not entered, so the case stays open and names it.
    pub fn begun(&self, first: &[&str], rest: &[&str]) -> bool {
        let entered = |key: &&str| self.num.contains_key(*key) || self.text.contains_key(*key) || self.list.contains_key(*key);
        let begun = first.iter().any(entered);
        if begun {
            first.iter().chain(rest).filter(|key| !entered(*key)).for_each(|key| note_fallback(key, String::new()));
        }
        begun
    }
    pub fn de(&self) -> bool {
        self.annex == AnnexChoice::De
    }
    pub fn ndp(&self, symbol: &str) -> f64 {
        ndp(self.annex, symbol)
    }
}

/// 📏️ Ranges of our numerical models for the design-case inputs that drive a loop, an allocation or a step size: limits of this program, not of the standard. The vocabulary declares the same ranges, see [`super`].
pub mod model_range {
    /// 🧮️ Strips of the section integration of A-13.
    pub const STEPS: (f64, f64) = (20.0, 240.0);
    /// 📈️ Curvatures tried per load level of A-13.
    pub const KAPPA_POINTS: (f64, f64) = (5.0, 60.0);
    /// ✂️ Interval halvings of the load factor of A-13.
    pub const BISECT: (f64, f64) = (4.0, 24.0);
    /// 📈️ Points of the interaction and moment-curvature curves of S-04 and S-11.
    pub const POINTS: (f64, f64) = (2.0, 200.0);
    /// 🧭️ Angle step in degrees of the biaxial slice of S-06, which needs at least eight points.
    pub const STEP_DEG: (f64, f64) = (1.0, 45.0);
    /// 🔥️ Section side in mm of the fire field of R-02 and R-03.
    pub const FIRE_SIDE: (f64, f64) = (20.0, 2500.0);
    /// ⏱️ Duration in minutes of the fire field of R-02 and R-03.
    pub const FIRE_MINUTES: (f64, f64) = (1.0, 240.0);
    /// 🔗️ Node index of the truss of ST-04.
    pub const TRUSS_NODE: (f64, f64) = (0.0, 49.0);
    /// ↔️ Supported direction of a truss node of ST-04.
    pub const TRUSS_DOF: (f64, f64) = (0.0, 1.0);
}

/// 🔖️ The classes a standard numbers: the ranges of the inputs that choose a row of its tables. The vocabulary declares the same ranges.
pub mod class_range {
    /// 🏗️ Structural classes S1 to S6 of EN 1992-1-1 Table 4.3N.
    pub const STRUCTURAL: (f64, f64) = (1.0, 6.0);
    /// 💧️ Tightness classes 0 to 3 of EN 1992-3 Table 7.105.
    pub const TIGHTNESS: (f64, f64) = (0.0, 3.0);
    /// 🧵️ Relaxation classes 1 to 3 of EN 1992-1-1 3.3.2(4).
    pub const RELAXATION: (f64, f64) = (1.0, 3.0);
}

/// 📏️ `value` of the input `key` when it lies within `least` and `most`, else the refusal that names the input and the range.
pub fn within(key: &str, value: f64, (least, most): (f64, f64)) -> Result<f64, Refusal> {
    if (least..=most).contains(&value) { Ok(value) } else { Err(Refusal::out_of_range(key, least..=most)) }
}

/// 🔢️ [`within`] for a count, a class or an index: a fraction is refused, never cut.
pub fn whole(key: &str, value: f64, range: (f64, f64)) -> Result<usize, Refusal> {
    let value = within(key, value, range)?;
    if value.fract() == 0.0 { Ok(value as usize) } else { Err(Refusal::whole_number(key)) }
}

/// 🧮️ `value` of the input `key` as a count of things of which there is at least one; the vocabulary refuses a fraction.
pub fn count(key: &str, value: f64) -> Result<f64, Refusal> {
    if value >= 1.0 { Ok(value) } else { Err(Refusal::out_of_range(key, 1.0..)) }
}

/// 📐️ Refuses a loaded width `inner` that is larger than the width `outer` its force spreads to, for which the splitting force would vanish or turn negative.
pub fn plate_within(inner_key: &str, inner: f64, outer_key: &str, outer: f64) -> Result<(), Refusal> {
    if inner <= outer { Ok(()) } else { Err(Refusal::new("input.width-beyond-spread", &[inner_key, outer_key], "The loaded width is larger than the width its force spreads to; correct one of these: {label}", "Die belastete Breite ist größer als die Breite, auf die sich ihre Kraft ausbreitet; eine dieser Eingaben berichtigen: {label}")) }
}

/// 🎚 How an outcome is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Limit,
    Minimum,
    Info,
}

/// 🔒️ Texts of an outcome whose resistance is only an upper bound, in English and German: why it stays open while it holds, why it certainly fails when it does not, and what to do while it is open.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bound {
    pub code: &'static str,
    pub key: &'static str,
    pub open: (&'static str, &'static str),
    pub proven: (&'static str, &'static str),
    pub action: (&'static str, &'static str),
}

impl Bound {
    /// ❔️ The refusal of what the bound does not decide.
    pub fn refusal(&self) -> Refusal {
        Refusal::unconfirmed(self.code, &[self.key], self.open.0, self.open.1)
    }
}

/// 🗣️ The calculation step of an outcome in English and German; a text of symbols alone serves both.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Steps {
    pub en: String,
    pub de: String,
}

impl Steps {
    pub fn new(en: impl Into<String>, de: impl Into<String>) -> Self {
        Self { en: en.into(), de: de.into() }
    }
}

impl From<&str> for Steps {
    fn from(symbols: &str) -> Self {
        Self::new(symbols, symbols)
    }
}

/// 🔢 Writes a number of a calculation step in one language.
type Written = fn(f64) -> String;

/// 🗣️ A step of symbols and numbers, written once per language: the first function gives the compact form of [`f`], the second the shortest exact one, both with the decimal comma in German.
pub fn bilingual(step: impl Fn(Written, Written) -> String) -> Steps {
    Steps { en: step(f, |value| value.to_string()), de: step(f_de, |value| german_number(value)) }
}

/// 📐 One quantity comparison or derived value of a verification; values are SI (Pa, N, m, N·m).
#[derive(Clone, Debug)]
pub struct Outcome {
    pub key: String,
    pub en: String,
    pub de: String,
    pub kind: QuantityKind,
    pub demand: f64,
    pub capacity: f64,
    pub mode: Mode,
    pub steps: Steps,
    pub bound: Option<Bound>,
}

impl Outcome {
    fn make(kind: QuantityKind, mode: Mode, key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: Steps) -> Self {
        Self { key: key.into(), en: en.into(), de: de.into(), kind, demand, capacity, mode, steps, bound: None }
    }
    pub fn bounded(self, bound: Option<Bound>) -> Self {
        Self { bound, ..self }
    }
    pub fn stress(key: &str, en: &str, de: &str, demand_mpa: f64, capacity_mpa: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Stress, Mode::Limit, key, en, de, demand_mpa * 1e6, capacity_mpa * 1e6, steps)
    }
    pub fn force(key: &str, en: &str, de: &str, demand_n: f64, capacity_n: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Force, Mode::Limit, key, en, de, demand_n, capacity_n, steps)
    }
    pub fn moment(key: &str, en: &str, de: &str, demand_nmm: f64, capacity_nmm: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Moment, Mode::Limit, key, en, de, demand_nmm / 1e3, capacity_nmm / 1e3, steps)
    }
    pub fn length(key: &str, en: &str, de: &str, demand_mm: f64, capacity_mm: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Length, Mode::Limit, key, en, de, demand_mm / 1e3, capacity_mm / 1e3, steps)
    }
    pub fn area(key: &str, en: &str, de: &str, demand_mm2: f64, capacity_mm2: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Area, Mode::Limit, key, en, de, demand_mm2 / 1e6, capacity_mm2 / 1e6, steps)
    }
    pub fn ratio(key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Dimensionless, Mode::Limit, key, en, de, demand, capacity, steps)
    }
    pub fn area_min(key: &str, en: &str, de: &str, provided_mm2: f64, required_mm2: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Area, Mode::Minimum, key, en, de, provided_mm2 / 1e6, required_mm2 / 1e6, steps)
    }
    pub fn length_min(key: &str, en: &str, de: &str, provided_mm: f64, required_mm: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Length, Mode::Minimum, key, en, de, provided_mm / 1e3, required_mm / 1e3, steps)
    }
    pub fn ratio_min(key: &str, en: &str, de: &str, provided: f64, required: f64, steps: Steps) -> Self {
        Self::make(QuantityKind::Dimensionless, Mode::Minimum, key, en, de, provided, required, steps)
    }
    pub fn info(key: &str, en: &str, de: &str, kind: QuantityKind, value_si: f64, steps: Steps) -> Self {
        Self::make(kind, Mode::Info, key, en, de, 0.0, value_si, steps)
    }
    pub fn num(key: &str, en: &str, de: &str, value: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Dimensionless, value, steps)
    }
    pub fn mpa(key: &str, en: &str, de: &str, value_mpa: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Stress, value_mpa * 1e6, steps)
    }
    pub fn mm(key: &str, en: &str, de: &str, value_mm: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Length, value_mm / 1e3, steps)
    }
    pub fn mm2(key: &str, en: &str, de: &str, value_mm2: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Area, value_mm2 / 1e6, steps)
    }
    pub fn n(key: &str, en: &str, de: &str, value_n: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Force, value_n, steps)
    }
    pub fn nmm(key: &str, en: &str, de: &str, value_nmm: f64, steps: Steps) -> Self {
        Self::info(key, en, de, QuantityKind::Moment, value_nmm / 1e3, steps)
    }
    pub fn utilization(&self) -> f64 {
        match self.mode {
            Mode::Info => 0.0,
            Mode::Limit => if self.capacity < f64::EPSILON { if self.demand.abs() < f64::EPSILON { 0.0 } else { f64::INFINITY } } else { self.demand / self.capacity },
            Mode::Minimum => if self.demand.abs() < f64::EPSILON { if self.capacity.abs() < f64::EPSILON { 0.0 } else { f64::INFINITY } } else { self.capacity / self.demand },
        }
    }
    pub fn value(&self) -> f64 {
        if self.mode == Mode::Info { self.capacity } else { self.demand }
    }
}

/// 🗂 One registry row: catalogue id, clause, titles, documented input keys, NDP basis symbols and evaluator.
pub struct Entry {
    pub id: &'static str,
    pub part: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub basis: &'static [&'static str],
    pub eval: fn(&Case) -> R,
}

/// 🏷 Entry constructor for the domain tables.
pub const fn entry_of(id: &'static str, part: &'static str, clause: &'static str, en: &'static str, de: &'static str, inputs: &'static [&'static str], basis: &'static [&'static str], eval: fn(&Case) -> R) -> Entry {
    Entry { id, part, clause, en, de, inputs, basis, eval }
}

/// 🔤 [`f`] with the decimal comma.
pub fn f_de(x: f64) -> String {
    german_number(f(x))
}

/// 🔤 Compact numeric formatting for explanation text.
pub fn f(x: f64) -> String {
    if x.abs() >= 1000.0 || (x != 0.0 && x.abs() < 0.01) { format!("{x:.4e}") } else { format!("{x:.4}") }
}
