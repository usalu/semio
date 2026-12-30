//! 📇️ Verification catalogue of EN 1995: the case input, the outcome of one verification and the registry that maps every catalogue id T-nn to its evaluator. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::{CheckBuilder, CheckStatus, Remedy};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// ⚠️ Result of one evaluator: its outcomes or the reason why the inputs are insufficient.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🧾 Inputs of one catalogue verification in standard units (N, mm, N/mm², degrees); keys are the camel-free snake names listed in [`Entry::inputs`]. An input that decides a verdict is read with [`Case::n`], [`Case::s`] or [`Case::choice`] and the case stays open while it is not entered; [`Case::o`] and [`Case::so`] take only the one value the registry has for the case, keep it and say it in the explanation (see [`Case::assumed`]).
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
    pub label: Option<(String, String)>,
    defaults: RefCell<BTreeMap<String, String>>,
    notes: RefCell<Vec<LocalizedCopy>>,
    overruled: RefCell<BTreeMap<String, (String, String)>>,
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self {
        Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new(), label: None, defaults: RefCell::default(), notes: RefCell::default(), overruled: RefCell::default() }
    }
    pub fn with_label(mut self, en: &str, de: &str) -> Self {
        self.label = Some((en.into(), de.into()));
        self
    }
    pub fn with_n(mut self, key: &str, value: f64) -> Self {
        self.num.insert(key.into(), value);
        self
    }
    pub fn with_s(mut self, key: &str, value: &str) -> Self {
        self.text.insert(key.into(), value.into());
        self
    }
    pub fn n(&self, key: &str) -> Result<f64, Refusal> {
        let value = self.num.get(key).copied().ok_or_else(|| Refusal::missing(key))?;
        let whole = || case_inputs::VOCABULARY.iter().any(|row| row.key == key && row.whole);
        if value.fract() != 0.0 && whole() { Err(Refusal::whole_number(key)) } else { Ok(value) }
    }
    pub fn opt(&self, key: &str) -> Option<f64> {
        self.num.get(key).copied()
    }
    pub fn o(&self, key: &str, default: f64) -> f64 {
        self.opt(key).unwrap_or_else(|| {
            self.taken(key, || if default.abs() >= UNBOUNDED { "∞".into() } else { f(default) });
            default
        })
    }
    /// 📏️ The size exponent s of laminated veneer lumber (EN 1995-1-1 3.4); no other product has one, so none is read or said for it.
    pub fn size_exponent(&self, product: TimberProduct) -> f64 {
        if product == TimberProduct::Lvl { self.o("s_lvl", default_size_exponent(product)) } else { 0.0 }
    }
    pub fn s(&self, key: &str) -> Result<&str, Refusal> {
        self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
    /// ☑️ The entered choice `key`; `Err` when it is not entered or none of `known`, so a choice the evaluator has no rule for never counts as another one.
    pub fn choice(&self, key: &str, known: &[&str]) -> Result<&str, Refusal> {
        let entered = self.s(key)?;
        if known.contains(&entered) { Ok(entered) } else { Err(Refusal::not_offered(key, entered)) }
    }
    /// 👯️ The inputs `keys` of one additional check: `None` while none of them is entered, `Err` with the first missing one as soon as any other is.
    pub fn together<const N: usize>(&self, keys: [&str; N]) -> Result<Option<[f64; N]>, Refusal> {
        if keys.iter().all(|key| self.opt(key).is_none()) {
            return Ok(None);
        }
        let mut values = [0.0; N];
        for (value, key) in values.iter_mut().zip(keys) {
            *value = self.n(key)?;
        }
        Ok(Some(values))
    }
    pub fn so<'a>(&'a self, key: &str, default: &'a str) -> &'a str {
        self.st(key).unwrap_or_else(|| {
            self.taken(key, || default.into());
            default
        })
    }
    pub fn st(&self, key: &str) -> Option<&str> {
        self.text.get(key).map(String::as_str)
    }
    fn taken(&self, key: &str, value: impl FnOnce() -> String) {
        if !self.defaults.borrow().contains_key(key) {
            self.defaults.borrow_mut().insert(key.into(), value());
        }
    }
    /// ⚖️ The entered resistance or factor `key` against the value `code` the standard gives for the same case: the smaller one governs, so an entry never hides a failure.
    pub fn least(&self, key: &str, code: f64) -> f64 {
        self.worse(key, code, f64::min)
    }
    /// ⚖️ The entered demand or reduction `key` against the value `code` the standard gives for the same case: the larger one governs.
    pub fn most(&self, key: &str, code: f64) -> f64 {
        self.worse(key, code, f64::max)
    }
    /// ⚖️ [`Case::least`] that says the value of the standard when `key` is not entered.
    pub fn o_least(&self, key: &str, code: f64) -> f64 {
        self.o(key, code);
        self.least(key, code)
    }
    /// ⚖️ [`Case::most`] that says the value of the standard when `key` is not entered.
    pub fn o_most(&self, key: &str, code: f64) -> f64 {
        self.o(key, code);
        self.most(key, code)
    }
    fn worse(&self, key: &str, code: f64, pick: fn(f64, f64) -> f64) -> f64 {
        let Some(entered) = self.opt(key) else { return code };
        let governing = pick(entered, code);
        if governing != entered {
            self.overrule(key, f(entered), f(governing));
        }
        governing
    }
    /// 🧽️ Forgets what an earlier evaluation of this case said, so a case that was changed since says only its own defaults.
    fn forget(&self) {
        self.defaults.borrow_mut().clear();
        self.notes.borrow_mut().clear();
        self.overruled.borrow_mut().clear();
    }
    fn overrule(&self, key: &str, entered: String, governing: String) {
        self.overruled.borrow_mut().insert(key.into(), (entered, governing));
    }
    /// 🌲️ The table value `value` of the product `own` of the strength class against the one of the material entered under `key`: the worse one governs, `None` where the table has no value.
    pub fn worse_material(&self, key: &str, own: &str, value: impl Fn(&str) -> Option<f64>, pick: fn(f64, f64) -> f64) -> Option<f64> {
        let table = value(own)?;
        let Some(entered) = self.st(key).filter(|material| *material != own) else { return Some(table) };
        let other = value(entered)?;
        let governing = pick(other, table);
        if governing != other {
            self.overrule(key, entered.into(), own.into());
        }
        Some(governing)
    }
    /// 📉️ ψ₂ of the variable action (EN 1990 Table A1.1): the registry row of the use category or action under `category`, otherwise the entered `psi_2`; `Err` without both. An entered ψ₂ that the category overrides is said.
    pub fn psi_2(&self) -> Result<f64, Refusal> {
        let Some(category) = self.st("category") else {
            return self.opt("psi_2").ok_or_else(|| Refusal::missing_any(&["category", "psi_2"]));
        };
        let row = psi_row(category).ok_or_else(|| Refusal::not_offered("category", category))?;
        let psi = ndp_number(&format!("ndp.en1990.psi.{row}.2"), self.annex);
        let label = case_inputs::VOCABULARY.iter().filter(|row| row.key == "category").flat_map(|row| row.choices.iter()).find(|choice| choice.value == category);
        let (en, de) = label.map_or((category, category), |choice| (choice.en, choice.de));
        let unused = self.opt("psi_2").filter(|entered| (entered - psi).abs() > 1e-9);
        let (over_en, over_de) = unused.map_or_else(Default::default, |entered| (format!("; the entered {entered} is not used"), format!("; der eingegebene Wert {} wird nicht verwendet", decimal_comma(entered))));
        let note = loc(&format!(" ψ₂ = {psi} of {en}{over_en}."), &format!(" ψ₂ = {} für {de}{over_de}.", decimal_comma(psi)));
        if !self.notes.borrow().contains(&note) {
            self.notes.borrow_mut().push(note);
        }
        Ok(psi)
    }
    /// 🗯️ The sentences on the registry values chosen by an input, then the sentence that names every input that was not entered and the value the evaluator took for it, then the one that names every entry less safe than the value of the standard; empty without any.
    pub fn assumed(&self, entry_id: &str) -> LocalizedCopy {
        let mut said = self.notes.borrow().iter().fold(loc("", ""), |all, note| loc(&format!("{}{}", all.en, note.en), &format!("{}{}", all.de, note.de)));
        let worded = |key: &str, value: &str| {
            let choice = input_row(entry_id, key).and_then(|row| row.choices.iter().find(|choice| choice.value == value));
            choice.map_or_else(|| entered_words(value), |choice| loc(choice.en, choice.de))
        };
        let shown = |key: &str, value: &str| {
            let (row, words) = (input_row(entry_id, key), worded(key, value));
            (format!("{} = {}", row.map_or(key, |row| row.en), words.en), format!("{} = {}", row.map_or(key, |row| row.de), words.de))
        };
        let (en, de): (Vec<String>, Vec<String>) = self.defaults.borrow().iter().map(|(key, value)| shown(key, value)).unzip();
        if !en.is_empty() {
            said = loc(&format!("{} Not entered, taken as: {}.", said.en, en.join("; ")), &format!("{} Nicht eingegeben, angesetzt: {}.", said.de, de.join("; ")));
        }
        let (en, de): (Vec<String>, Vec<String>) = self
            .overruled
            .borrow()
            .iter()
            .map(|(key, (entered, governing))| {
                let ((en, de), used) = (shown(key, entered), worded(key, governing));
                (format!("{en} (used: {})", used.en), format!("{de} (angesetzt: {})", used.de))
            })
            .unzip();
        if !en.is_empty() {
            said = loc(&format!("{} Entered, but less safe than the value of the standard: {}.", said.en, en.join("; ")), &format!("{} Eingegeben, aber weniger sicher als der Normwert: {}.", said.de, de.join("; ")));
        }
        said
    }
    pub fn de(&self) -> bool {
        self.annex == AnnexChoice::De
    }
}

/// 🗂️ The registry row `ndp.en1990.psi.<row>` of a use category A–H, of snow or of wind.
fn psi_row(category: &str) -> Option<&'static str> {
    Some(match category {
        "a" => "residential",
        "b" => "office",
        "c" => "congregation",
        "d" => "retail",
        "e" => "storage",
        "f" => "traffic_light",
        "g" => "traffic_heavy",
        "h" => "roof",
        "snow" => "snow",
        "snowHigh" => "snow_high",
        "wind" => "wind",
        _ => return None,
    })
}

/// ♾️ A default of at least this size stands for a length or a strength without a bound.
const UNBOUNDED: f64 = 1e9;

/// 🏷️ The vocabulary row of the input `key` of a catalogue entry, the one scoped to it before a general one.
pub fn input_row(entry_id: &str, key: &str) -> Option<&'static semio_s_plugin_norm_compliance::design_case::InputSpec> {
    let mut rows = case_inputs::VOCABULARY.iter().filter(|row| row.key == key && row.applies_to(entry_id));
    let first = rows.next()?;
    Some(rows.find(|row| !row.scope.is_empty()).unwrap_or(first))
}

/// 🎚 How an outcome is judged.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Limit,
    Info,
}

/// ⚓️ What the limit of a check rests on beside the registry rows it cites.
#[derive(Clone, Debug, PartialEq)]
pub enum Basis {
    Registry,
    Withheld(LocalizedCopy),
    Open(LocalizedCopy),
}

impl Basis {
    /// ✋️ A comparison outside the bounds of the model of this program: the check gives no pass, a fail stays.
    pub fn withheld(en: &str, de: &str) -> Self {
        Self::Withheld(loc(&format!("No pass: {en}."), &format!("Nicht erfüllt: {de}.")))
    }
    /// 🚧️ A comparison that proves nothing: the check gives neither a pass nor a fail.
    pub fn open(en: &str, de: &str) -> Self {
        Self::Open(loc(&format!("No verdict: {en}."), &format!("Kein Urteil: {de}.")))
    }
    /// ⚖️ The builder of a check with this utilisation, without a verdict where the basis gives none.
    pub fn judged(&self, builder: CheckBuilder, utilization: f64) -> CheckBuilder {
        match self {
            Self::Open(_) => builder.status(CheckStatus::UnverifiedBasis),
            Self::Withheld(_) if semio_s_plugin_norm_compliance::within_limit(utilization) => builder.status(CheckStatus::UnverifiedBasis),
            _ => builder,
        }
    }
    /// 🗣️ The explanation of a check followed by the reason of its basis.
    pub fn said(&self, text: &LocalizedCopy) -> LocalizedCopy {
        match self {
            Self::Registry => text.clone(),
            Self::Withheld(reason) | Self::Open(reason) => loc(&format!("{} {}", text.en, reason.en), &format!("{} {}", text.de, reason.de)),
        }
    }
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
    pub basis: Basis,
    pub ndps: Vec<&'static str>,
    pub steps: LocalizedCopy,
}

impl Outcome {
    fn make(kind: QuantityKind, mode: Mode, key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: LocalizedCopy) -> Self {
        Self { key: key.into(), en: en.into(), de: de.into(), kind, demand, capacity, mode, basis: Basis::Registry, ndps: Vec::new(), steps }
    }
    /// ✋️ This outcome on [`Basis::withheld`].
    pub fn withheld(self, en: &str, de: &str) -> Self {
        Self { basis: Basis::withheld(en, de), ..self }
    }
    /// 🚧️ This outcome on [`Basis::open`].
    pub fn open(self, en: &str, de: &str) -> Self {
        Self { basis: Basis::open(en, de), ..self }
    }
    /// 🏛️ This outcome without a pass while the member may buckle: the case takes no buckling length, and the full strength is the favourable end.
    pub fn held(self, buckles: bool, (en, de): (&str, &str)) -> Self {
        if buckles { self.withheld(en, de) } else { self }
    }
    /// 🔖️ This outcome with registry rows that it alone reads, not the other outcomes of the case.
    pub fn citing(mut self, reads: &[&'static str]) -> Self {
        self.ndps.extend(reads);
        self
    }
    pub fn stress(key: &str, en: &str, de: &str, demand_mpa: f64, capacity_mpa: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Stress, Mode::Limit, key, en, de, demand_mpa * 1e6, capacity_mpa * 1e6, steps)
    }
    pub fn force(key: &str, en: &str, de: &str, demand_n: f64, capacity_n: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Force, Mode::Limit, key, en, de, demand_n, capacity_n, steps)
    }
    pub fn moment(key: &str, en: &str, de: &str, demand_nmm: f64, capacity_nmm: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Moment, Mode::Limit, key, en, de, demand_nmm / 1e3, capacity_nmm / 1e3, steps)
    }
    pub fn length(key: &str, en: &str, de: &str, demand_mm: f64, capacity_mm: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Length, Mode::Limit, key, en, de, demand_mm / 1e3, capacity_mm / 1e3, steps)
    }
    pub fn ratio(key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Dimensionless, Mode::Limit, key, en, de, demand, capacity, steps)
    }
    pub fn accel(key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: LocalizedCopy) -> Self {
        Self::make(QuantityKind::Acceleration, Mode::Limit, key, en, de, demand, capacity, steps)
    }
    pub fn info(key: &str, en: &str, de: &str, kind: QuantityKind, value_si: f64, steps: LocalizedCopy) -> Self {
        Self::make(kind, Mode::Info, key, en, de, 0.0, value_si, steps)
    }
    pub fn utilization(&self) -> f64 {
        if self.mode == Mode::Info {
            0.0
        } else if self.capacity.abs() < f64::EPSILON {
            if self.demand > 0.0 { f64::INFINITY } else { 0.0 }
        } else {
            self.demand / self.capacity
        }
    }
}

/// 🗂 One registry row: catalogue id, clause, titles, documented input keys and evaluator.
pub struct Entry {
    pub id: &'static str,
    pub part: &'static str,
    pub clause: &'static str,
    pub en: &'static str,
    pub de: &'static str,
    pub inputs: &'static [&'static str],
    pub eval: fn(&Case) -> R,
}

/// 🗄 Every catalogue entry T-01 … T-124 implemented by this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [cross_sections::ENTRIES, stability::ENTRIES, varying_sections::ENTRIES, serviceability::ENTRIES, connections::ENTRIES, components::ENTRIES, fire::ENTRIES, bridges::ENTRIES] {
        all.extend(group.iter());
    }
    all
}

/// 🔎 Entry by catalogue id such as `T-45`.
pub fn entry(id: &str) -> Option<&'static Entry> {
    registry().into_iter().find(|e| e.id == id)
}

fn subject(case: &Case) -> SubjectRef {
    let (en, de) = case.label.clone().unwrap_or_else(|| (case.id.clone(), case.id.clone()));
    SubjectRef::new(&case.id, format!("cases[id={}]", case.id), loc(&en, &de))
}

/// 🧾 Raw outcomes of one catalogue entry, `Err` with the reason when inputs are missing or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R {
    (entry(entry_id).ok_or_else(|| Refusal::new("catalogue.unknown-entry", &[], "There is no catalogue entry “{value}”", "Den Katalogeintrag „{value}“ gibt es nicht").with_value(entry_id))?.eval)(case)
}

/// 🧮 Evaluate one case against its catalogue entry; a missing or refused input yields a single result without a verdict (`unverifiedBasis`) that names it.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1995.{entry_id}.unknown"), "EN 1995", ClauseId::new("EN 1995", "§0", "0"), subject(case), loc("Unknown catalogue entry", "Unbekannter Katalogeintrag"))
            .annex(case.annex)
            .explanation(loc(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}.")))
            .status(CheckStatus::UnverifiedBasis)
            .remedy(Remedy::advisory(subject(case), loc("Select a catalogue entry.", "Katalogeintrag wählen.")))
            .build()];
    };
    let base = |key: &str, en: &str, de: &str| {
        CheckResult::assess(format!("en1995.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, ClauseId::new(e.part, format!("§{}", e.clause), e.clause), subject(case), loc(en, de)).annex(case.annex)
    };
    case.forget();
    let (evaluated, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (e.eval)(case));
    match evaluated {
        Err(refusal) => vec![refusal.row::<En1995Cases>(base("input", e.en, e.de), e.id, Some(&case.id))],
        Ok(outcomes) => {
            let assumed = case.assumed(e.id);
            outcomes
            .into_iter()
            .map(|o| {
                let title_en = format!("{} – {}", e.en, o.en);
                let title_de = format!("{} – {}", e.de, o.de);
                let head = base(&o.key, &title_en, &title_de).remedies_attached_by("evaluate_case");
                let capacity = Quantity::new(o.kind, o.capacity);
                let judged = match o.mode {
                    Mode::Info => head.informative(capacity),
                    Mode::Limit => o.basis.judged(head.utilization(Quantity::new(o.kind, o.demand), capacity), o.utilization()),
                };
                judged.explanation(o.basis.said(&loc(&format!("{}{}", o.steps.en, assumed.en), &format!("{}{}", o.steps.de, assumed.de)))).ndps(&read).ndps(&o.ndps).build()
            })
            .collect()
        }
    }
}

/// ⏱️ k_mod of a case: the smaller of the entered value and of `table` for the load duration and the service class; the entry stands alone only while one of the two is missing.
pub fn entered_kmod(c: &Case, table: impl Fn(LoadDuration, u8) -> Option<f64>) -> Result<f64, Refusal> {
    if c.opt("kmod").is_some() && (c.opt("sc").is_none() || c.st("duration").is_none()) {
        return c.n("kmod");
    }
    let sc = c.n("sc")? as u8;
    Ok(c.least("kmod", table(parse_load_duration(c.s("duration")?)?, sc).ok_or_else(|| Refusal::new("value.k-mod-not-given", &["sc"], "The standard gives no k_mod for this material in the entered service class", "Für diesen Werkstoff gibt die Norm in der angegebenen Nutzungsklasse kein k_mod an"))?))
}

/// 🗓️ The design situations of a case: k_mod and γ_M depend on them.
pub const SITUATIONS: &[&str] = &["persistent", "accidental", "fire"];

/// 🌲 Material data shared by the verifications: tabulated row, k_mod, γ_M and size factor source.
pub struct Mat {
    pub row: StrengthRow,
    pub kmod: f64,
    pub gamma: f64,
    pub accidental: bool,
}

impl Mat {
    /// 🌲 The strength row of the class alone, for checks that read neither k_mod nor γ_M.
    pub fn graded(c: &Case) -> Result<StrengthRow, Refusal> {
        let class = c.s("class")?;
        strength_row(class).ok_or_else(|| Refusal::not_offered("class", class))
    }
    pub fn load(c: &Case) -> Result<Self, Refusal> {
        let row = Self::graded(c)?;
        let situation = c.choice("situation", SITUATIONS)?;
        let accidental = situation != "persistent";
        let own = product_key(row.product);
        let kmod = if situation == "fire" {
            c.least("kmod", 1.0)
        } else {
            entered_kmod(c, |duration, sc| c.worse_material("material", own, |material| k_mod_for(material, sc, duration), f64::min))?
        };
        let gamma = c.most("gamma_m", c.worse_material("material_gamma", own, |material| gamma_m_for(c.annex, material, accidental), f64::max).ok_or_else(|| Refusal::new("value.gamma-m-not-given", &["class"], "The standard gives no partial factor γ_M for the material of this strength class", "Für den Werkstoff dieser Festigkeitsklasse gibt die Norm keinen Teilsicherheitsbeiwert γ_M an"))?);
        Ok(Self { row, kmod, gamma, accidental })
    }
    pub fn fd(&self, characteristic: f64) -> f64 {
        self.kmod * characteristic / self.gamma
    }
    /// ➕️ The factor on f_t,0,k: k_h of the larger side (EN 1995-1-1 3.2(3), 3.3(3)), for laminated veneer lumber k_l of the member length (3.4(4)).
    pub fn tension_factor(&self, c: &Case, s: &Sec) -> Result<f64, Refusal> {
        if self.row.product != TimberProduct::Lvl {
            return Ok(self.kh_bending(c, c.most("kh_dim", s.b.max(s.h))));
        }
        Ok(c.least("kh", lvl_length_factor(c.n("length")?, c.size_exponent(TimberProduct::Lvl))))
    }
    pub fn kh_bending(&self, c: &Case, dim_mm: f64) -> f64 {
        c.least("kh", size_factor_kh(self.row.product, self.row.rho_k, dim_mm, c.size_exponent(self.row.product)))
    }
}

/// 📏️ The size exponent s of a product without a declared value: the registry row for laminated veneer lumber (EN 1995-1-1 3.4), 0 for every other product.
pub fn default_size_exponent(product: TimberProduct) -> f64 {
    if product == TimberProduct::Lvl { ndp_common("ndp.en1995.lvl.size-exponent") } else { 0.0 }
}

/// 📏 Size factor k_h of EN 1995-1-1 3.2(3), 3.3, 3.4 for the dimension that governs the strength; solid timber has no size factor when its characteristic density `rho_k` (kg/m³, from the strength-class row) is above the limit of the registry row `ndp.en1995.kh.density-limit` (700 kg/m³, EN 1995-1-1 3.2(3)), every other solid class including the hardwood classes up to D60 has. Solid timber and glulam only gain below their reference depth; laminated veneer lumber also loses above 300 mm (3.4(3)).
pub fn size_factor_kh(product: TimberProduct, rho_k: f64, dim_mm: f64, lvl_exponent: f64) -> f64 {
    let h = dim_mm.max(1.0);
    match product {
        TimberProduct::Solid if rho_k > ndp_common("ndp.en1995.kh.density-limit") => 1.0,
        TimberProduct::Solid => (150.0 / h).powf(0.2).clamp(1.0, 1.3),
        TimberProduct::Glulam => (600.0 / h).powf(0.1).clamp(1.0, 1.1),
        TimberProduct::Lvl => (300.0 / h).powf(lvl_exponent).min(1.2),
        TimberProduct::Clt => 1.0,
    }
}

/// 📏️ The length factor k_l of laminated veneer lumber in tension of EN 1995-1-1 3.4(4): below 1 for members longer than 3 m.
pub fn lvl_length_factor(length_mm: f64, lvl_exponent: f64) -> f64 {
    (3000.0 / length_mm.max(1.0)).powf(lvl_exponent / 2.0).min(1.1)
}

/// 📦️ The volume factor k_vol of a stressed volume in mm³ (EN 1995-1-1 6.1.3, 6.51): (V₀/V)^0.2 with V₀ = 0.01 m³ for glued laminated timber and laminated veneer lumber; solid timber gains nothing from a small volume.
pub fn volume_factor(product: TimberProduct, volume_mm3: f64) -> f64 {
    let k = (1e7 / volume_mm3).powf(0.2);
    if matches!(product, TimberProduct::Glulam | TimberProduct::Lvl) { k } else { k.min(1.0) }
}

/// 🏛️ Bending without a length against lateral buckling.
pub const LATERAL: (&str, &str) = (
    "this case has no length against lateral buckling, so k_crit = 1 (held laterally) is assumed; enter that the member is held laterally or verify the lateral buckling as design case T-22",
    "dieser Fall enthält keine Länge gegen Kippen, daher ist k_crit = 1 (seitlich gehalten) angesetzt; eingeben, dass das Bauteil seitlich gehalten ist, oder das Kippen als Einzelnachweis T-22 führen",
);

/// 🧷️ Whether bending `moment` about the strong axis may tilt a rectangle `b` × `h`: deeper than wide and not entered as held laterally.
pub fn may_tilt(c: &Case, b: f64, h: f64, moment: f64) -> bool {
    h > b && moment > 0.0 && !c.opt("restrained").is_some_and(|held| held > 0.5)
}

/// 📐 Cross-section values in mm, mm², mm⁴, mm³: those of the rectangle b × h, or smaller entered ones; no section inside the rectangle has larger ones.
pub struct Sec {
    pub b: f64,
    pub h: f64,
    pub a: f64,
    pub iy: f64,
    pub iz: f64,
    pub wy: f64,
    pub wz: f64,
}

impl Sec {
    pub fn load(c: &Case) -> Result<Self, Refusal> {
        let (b, h) = (c.n("b")?, c.n("h")?);
        let a = c.least("area", b * h);
        let iy = c.least("i_y", b * h.powi(3) / 12.0);
        let iz = c.least("i_z", h * b.powi(3) / 12.0);
        let wy = c.least("w_y", b * h * h / 6.0);
        let wz = c.least("w_z", h * b * b / 6.0);
        if a <= 0.0 || iy <= 0.0 || wy <= 0.0 {
            return Err(Refusal::new("input.no-cross-section", &["b", "h"], "The cross-section has no area; enter values greater than 0 for: {label}", "Der Querschnitt hat keine Fläche; Werte größer als 0 angeben für: {label}"));
        }
        Ok(Self { b, h, a, iy, iz, wy, wz })
    }
    /// 🧮️ k_m of EN 1995-1-1 6.1.6 (2): b and h describe a rectangle, so only another entered shape takes 1.0.
    pub fn km(&self, c: &Case) -> f64 {
        c.most("km", if matches!(c.st("shape"), None | Some("rect")) { 0.7 } else { 1.0 })
    }
}

/// 🔤 Compact numeric formatting for explanation text.
pub(super) fn f(x: f64) -> String {
    if x.abs() >= 1000.0 || (x != 0.0 && x.abs() < 0.01) { format!("{x:.4e}") } else { format!("{x:.4}") }
}

/// 🇩🇪️ [`f`] with the decimal comma of German text.
fn f_de(x: f64) -> String {
    f(x).replace('.', ",")
}

/// 🧮️ A formula without words as calculation step of both languages; `text` gets the writer of the numbers.
pub(super) fn both(text: impl Fn(fn(f64) -> String) -> String) -> LocalizedCopy {
    loc(&text(f), &text(f_de))
}

/// 🗣️ A calculation step with words: the English and the German sentence, each with its writer of the numbers.
pub(super) fn said(en: impl FnOnce(fn(f64) -> String) -> String, de: impl FnOnce(fn(f64) -> String) -> String) -> LocalizedCopy {
    loc(&en(f), &de(f_de))
}

/// 🏷️ The label of the stored choice `value` of the input `key`, as the properties window shows it; an entry without a choice table as it was entered.
pub fn input_choice_label(key: &str, value: &str) -> LocalizedCopy {
    case_inputs::VOCABULARY.iter().filter(|row| row.key == key).flat_map(|row| row.choices.iter()).find(|choice| choice.value == value).map_or_else(|| loc(value, value), |choice| loc(choice.en, choice.de))
}

/// ✍️ An entry without a choice table in both languages: a timber product by its label, a number with the decimal sign of the language.
fn entered_words(value: &str) -> LocalizedCopy {
    if value.parse::<f64>().is_ok() { loc(value, &value.replace('.', ",")) } else { input_choice_label("product", value) }
}

pub use semio_s_artifact_norm_en1995_kernel_catalogue_data::case_inputs;

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "🧪️tests/🗣️german-reasons/🦀️.rs"]
mod german_reasons;
