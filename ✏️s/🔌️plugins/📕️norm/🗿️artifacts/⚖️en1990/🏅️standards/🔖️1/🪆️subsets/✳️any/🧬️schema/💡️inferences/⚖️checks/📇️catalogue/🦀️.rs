//! 📇️ Verification catalogue of EN 1990: the case input, the outcome of one verification and the registry that maps every catalogue id E90.nn to its evaluator. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::design_case::inline_label;
use semio_s_plugin_norm_compliance::Refusal;
use std::collections::BTreeMap;
use std::ops::Bound;

/// ⚠️ Result of one evaluator: its outcomes or the refusal that names the inputs to complete or correct.
pub type R = Result<Vec<Outcome>, Refusal>;

/// 🧾 Inputs of one catalogue verification (forces in N, lengths in m unless a key says mm, stresses in N/mm²); keys are listed in [`Entry::inputs`].
#[derive(Clone, Debug)]
pub struct Case {
    pub id: String,
    pub annex: AnnexChoice,
    pub num: BTreeMap<String, f64>,
    pub text: BTreeMap<String, String>,
}

impl Case {
    pub fn new(id: &str, annex: AnnexChoice) -> Self {
        Self { id: id.into(), annex, num: BTreeMap::new(), text: BTreeMap::new() }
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
        self.num.get(key).copied().ok_or_else(|| Refusal::missing(key))
    }
    pub fn opt(&self, key: &str) -> Option<f64> {
        self.num.get(key).copied()
    }
    fn entered(&self, key: &str) -> bool {
        self.num.contains_key(key) || self.text.contains_key(key)
    }
    fn absent_or_zero(&self, key: &str) -> bool {
        self.opt(key).is_none_or(|value| value == 0.0)
    }
    /// 🙋️ Refuses the case while one of the inputs is missing and names all of them; no evaluator replaces a missing input by a value.
    fn needs(&self, keys: &[&str]) -> Result<(), Refusal> {
        let missing: Vec<&str> = keys.iter().copied().filter(|key| !self.entered(key)).collect();
        match missing[..] {
            [] => Ok(()),
            [key] => Err(Refusal::missing(key)),
            _ => Err(Refusal::missing_all(&missing)),
        }
    }
    /// 🧩️ Which comparisons of an entry are in use: the first entered input of a group (its needed inputs, then its optional limits) asks for the needed ones.
    fn groups<const N: usize>(&self, groups: [(&[&'static str], &[&'static str]); N]) -> Result<[bool; N], Refusal> {
        let used = groups.map(|(needed, optional)| needed.iter().chain(optional).any(|key| self.entered(key)));
        let needed: Vec<&str> = groups.iter().zip(used).filter(|(_, used)| *used).flat_map(|((needed, _), _)| needed.iter().copied()).collect();
        self.needs(&needed).map(|()| used)
    }
    /// 📏️ The entered limit, else the value the registry row `id` holds for the annex; [`Outcome::registry_limit`] names it in the row.
    fn limit(&self, key: &str, id: &str) -> f64 {
        let recommended = ndp(self.annex, id);
        self.opt(key).unwrap_or(recommended)
    }
    /// 🔽️ The entered choice of a picker input; only the choices its vocabulary row offers are accepted.
    fn choice(&self, key: &str) -> Result<&str, Refusal> {
        let value = self.s(key)?;
        let offered = case_inputs::VOCABULARY.iter().filter(|row| row.key == key).flat_map(|row| row.choices).any(|choice| choice.value == value);
        if offered { Ok(value) } else { Err(Refusal::not_offered(key, value)) }
    }
    /// 🔢️ A class or category input from `lo` to `hi`; its vocabulary row is marked whole, so a document with a value between two classes is refused before.
    fn class(&self, key: &str, lo: u8, hi: u8) -> Result<u8, Refusal> {
        let value = self.n(key)?;
        within(value, f64::from(lo), f64::from(hi), key)?;
        Ok(value as u8)
    }
    pub fn s(&self, key: &str) -> Result<&str, Refusal> {
        self.text.get(key).map(String::as_str).ok_or_else(|| Refusal::missing(key))
    }
    fn domain(&self) -> Result<Domain, Refusal> {
        match self.choice("structure")? {
            "building" => Ok(Domain::Building),
            "bridge" => Ok(Domain::Bridge),
            other => Err(Refusal::not_offered("structure", other)),
        }
    }
    fn k_fi(&self) -> Result<f64, Refusal> {
        k_fi_for_rc(self.annex, self.class("rc", 1, 3)?).ok_or_else(|| outside("rc", 1.0, 3.0))
    }
    fn context(&self, set: FactorSet) -> Result<Context, Refusal> {
        self.context_in(self.domain()?, set)
    }
    /// 🌉️ The combination context of a fixed domain: every domain rule (such as wind without temperature on bridges) follows from the domain given here.
    fn context_in(&self, domain: Domain, set: FactorSet) -> Result<Context, Refusal> {
        Ok(Context::new(self.annex, domain, set, self.k_fi()?))
    }
    /// 🧊️ The context of the accidental, seismic and serviceability combinations, which contain neither γ_F nor K_FI (6.4.3.3, 6.4.3.4, 6.5.3).
    fn unfactored_context(&self) -> Result<Context, Refusal> {
        Ok(Context::new(self.annex, self.domain()?, FactorSet::StrB, 1.0))
    }
    /// 🌨️ The ψ row of a category: snow needs the altitude that decides between its two rows.
    fn psi_category(&self, category: &str) -> Result<String, Refusal> {
        let altitude = if matches!(category, "snow" | "snow_high") { self.n("altitude")? } else { 0.0 };
        Ok(resolve_psi_category(self.annex, category, altitude))
    }
    fn actions(&self) -> Result<Vec<Action>, Refusal> {
        let mut actions = Action::parse_list(self.s("actions")?)?;
        if actions.is_empty() {
            return Err(Refusal::missing("actions"));
        }
        for action in actions.iter_mut().filter(|action| action.class == ActionClass::Variable) {
            action.category = self.psi_category(&action.category)?;
        }
        Ok(actions)
    }
    /// 🏋️ The actions of a combination without a design accident or earthquake; a list without a permanent, prestressing or variable action is refused, because its effect of 0 would prove nothing.
    fn lasting_actions(&self) -> Result<Vec<Action>, Refusal> {
        let actions = self.actions()?;
        let lasting = actions.iter().any(|action| matches!(action.class, ActionClass::Permanent | ActionClass::Prestress | ActionClass::Variable));
        if lasting { Ok(actions) } else { Err(Refusal::new("value.action-class", &["actions"], "This combination needs a permanent, prestressing or variable action (class G, P or Q)", "Diese Kombination braucht eine ständige, eine Vorspann- oder eine veränderliche Einwirkung (Klasse G, P oder Q)")) }
    }
    /// 🕳️ The inputs that leave every combination of the case open: an action of 0, or snow with the altitude 0, which decides its ψ factors.
    fn open_combination(&self, inputs: &[&str]) -> Vec<&'static str> {
        let actions = if inputs.contains(&"actions") { self.actions().unwrap_or_default() } else { Vec::new() };
        let snow = actions.iter().any(|action| action.class == ActionClass::Variable && matches!(action.category.as_str(), "snow" | "snow_high"));
        let mut open = Vec::new();
        if actions.iter().any(|action| action.value == 0.0) {
            open.push("actions");
        }
        if snow && self.absent_or_zero("altitude") {
            open.push("altitude");
        }
        open
    }
}

/// 🎚 How an outcome is judged; a notice compares with no limit: it is met with a demand of 0 and warns otherwise.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Limit,
    Minimum,
    Advisory,
    Notice,
    Info,
}

/// 📐 One quantity comparison or derived value of a verification; `demand` is the effect (or the required minimum) and `capacity` the limit (or the provided value).
#[derive(Clone, Debug)]
pub struct Outcome {
    pub key: String,
    pub en: String,
    pub de: String,
    pub kind: QuantityKind,
    pub demand: f64,
    pub capacity: f64,
    pub mode: Mode,
    pub steps: String,
    pub steps_de: String,
    pub open: Vec<&'static str>,
    pub basis: Option<LocalizedCopy>,
    pub registry_free: bool,
}

impl Outcome {
    fn make(kind: QuantityKind, mode: Mode, key: &str, en: &str, de: &str, demand: f64, capacity: f64, steps: String) -> Self {
        Self { key: key.into(), en: en.into(), de: de.into(), kind, demand, capacity, mode, steps_de: german_steps(&steps), steps, open: Vec::new(), basis: None, registry_free: false }
    }
    /// 📝 German calculation steps; the constructors set both languages from the language-neutral formula. Calculated numbers get the decimal comma.
    pub fn steps_de(mut self, text: impl Into<String>) -> Self {
        let text: String = text.into();
        self.steps_de = german_steps(&text);
        self
    }
    /// 🕳️ Names the inputs a comparison rests on: while one of them is absent or 0, a met comparison stays open.
    fn rests_on(mut self, case: &Case, keys: &[&'static str]) -> Self {
        self.open.extend(keys.iter().copied().filter(|key| case.absent_or_zero(key)));
        self
    }
    /// 📏️ Names the registry row that supplies the limit while no own one is entered; its value and status stand in the citation of the row.
    fn registry_limit(mut self, case: &Case, key: &str, id: &str) -> Self {
        if !case.entered(key) {
            let name = input_name(key);
            self.steps += &format!(". No own limit is entered for {}: the registry value {id} applies.", name.en);
            self.steps_de += &format!(". Für {} ist kein eigener Grenzwert eingetragen: Es gilt der Registerwert {id}.", name.de);
        }
        self
    }
    /// 📕️ Gives the reason why a met comparison stays open because of its basis.
    fn resting_on(mut self, note: Option<LocalizedCopy>) -> Self {
        self.basis = note;
        self
    }
    /// 🆓️ Marks an outcome that compares no registry value, so that it does not cite the ones its entry reads for other outcomes.
    fn without_registry(mut self) -> Self {
        self.registry_free = true;
        self
    }
    /// 🚧️ Names an entered bound that is not positive: a comparison it lets pass stays open, a failing one stays a failure.
    fn positive_bound(mut self, case: &Case, key: &'static str) -> Self {
        if case.opt(key).is_some_and(|value| value <= 0.0) {
            self.open.push(key);
        }
        self
    }
    pub fn limit(key: &str, en: &str, de: &str, kind: QuantityKind, demand: f64, capacity: f64, steps: String) -> Self {
        Self::make(kind, Mode::Limit, key, en, de, demand, capacity, steps)
    }
    /// ➖️ A demand limited in magnitude: a movement, an acceleration or an effect against its direction exceeds the limit like one along it.
    pub fn magnitude(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, capacity: f64, steps: String) -> Self {
        Self::limit(key, en, de, kind, value.abs(), capacity, steps)
    }
    pub fn minimum(key: &str, en: &str, de: &str, kind: QuantityKind, provided: f64, required: f64, steps: String) -> Self {
        Self::make(kind, Mode::Minimum, key, en, de, required, provided, steps)
    }
    pub fn advisory(key: &str, en: &str, de: &str, kind: QuantityKind, provided: f64, required: f64, steps: String) -> Self {
        Self::make(kind, Mode::Advisory, key, en, de, required, provided, steps)
    }
    pub fn notice(key: &str, en: &str, de: &str, kind: QuantityKind, deviation: f64, steps: String) -> Self {
        Self::make(kind, Mode::Notice, key, en, de, deviation, 0.0, steps)
    }
    pub fn info(key: &str, en: &str, de: &str, kind: QuantityKind, value: f64, steps: String) -> Self {
        Self::make(kind, Mode::Info, key, en, de, 0.0, value, steps)
    }
    pub fn utilization(&self) -> f64 {
        match self.mode {
            Mode::Info | Mode::Notice => 0.0,
            Mode::Limit => {
                if self.capacity.abs() < f64::EPSILON { 0.0 } else { self.demand / self.capacity }
            }
            Mode::Minimum | Mode::Advisory => {
                if self.capacity >= self.demand { self.demand / self.capacity.max(self.demand).max(f64::EPSILON) } else { self.capacity / self.demand.max(f64::EPSILON) }
            }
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

/// 🗄 Every catalogue entry E90.01 … E90.30 implemented by this artifact.
pub fn registry() -> Vec<&'static Entry> {
    let mut all: Vec<&'static Entry> = Vec::new();
    for group in [BASIS_ENTRIES, ACTION_ENTRIES, COMBINATION_ENTRIES, ANNEX_ENTRIES, RELIABILITY_ENTRIES] {
        all.extend(group.iter());
    }
    all
}

/// 🔎 Entry by catalogue id such as `E90.16`.
pub fn entry(id: &str) -> Option<&'static Entry> {
    registry().into_iter().find(|e| e.id == id)
}

fn loc(en: &str, de: &str) -> LocalizedCopy {
    LocalizedCopy::new(en, de)
}

/// 🏷️ The label of an input in the quotation marks of each language, as the refusals name it.
fn input_name(key: &str) -> LocalizedCopy {
    let row = case_inputs::VOCABULARY.iter().find(|row| row.key == key);
    debug_assert!(row.is_some(), "{key} is no input of the vocabulary");
    let label = |text: Option<&'static str>| text.map_or(key, inline_label).to_owned();
    LocalizedCopy::new(format!("“{}”", label(row.map(|row| row.en))), format!("„{}“", label(row.map(|row| row.de))))
}

fn subject(case: &Case) -> SubjectRef {
    SubjectRef::new(&case.id, format!("catalogue[id={}]", case.id), loc(&case.id, &case.id))
}

/// 🧾 Raw outcomes of one catalogue entry, `Err` with the reason when inputs are missing or the id is unknown.
pub fn evaluate_outcomes(entry_id: &str, case: &Case) -> R {
    (entry(entry_id).ok_or_else(|| Refusal::new("catalogue.unknown-entry", &[], format!("The catalogue has no entry {entry_id}"), format!("Der Katalog hat keinen Eintrag {entry_id}")))?.eval)(case)
}

/// 🕳️ Leaves a met comparison open while an input it rests on is absent or 0, or because of its basis.
fn leave_open(builder: semio_s_plugin_norm_compliance::CheckBuilder, case: &Case, outcome: &Outcome, shared: &[&'static str]) -> semio_s_plugin_norm_compliance::CheckBuilder {
    let keys: Vec<&str> = outcome.open.iter().chain(shared).copied().collect();
    let note = |text: &str, german: bool| outcome.basis.as_ref().map_or_else(|| text.to_string(), |basis| format!("{}. {}", text.trim_end_matches('.'), if german { &basis.de } else { &basis.en }));
    let (steps, steps_de) = (note(&outcome.steps, false), note(&outcome.steps_de, true));
    if keys.is_empty() {
        return if outcome.basis.is_some() { builder.status(CheckStatus::UnverifiedBasis).explanation(loc(&steps, &steps_de)) } else { builder };
    }
    let names: Vec<LocalizedCopy> = keys.iter().map(|key| input_name(key)).collect();
    let listed = |german: bool| names.iter().map(|name| if german { name.de.as_str() } else { name.en.as_str() }).collect::<Vec<_>>().join(", ");
    let open = builder.status(CheckStatus::UnverifiedBasis).explanation(loc(
        &format!("{steps} The check stays open: the input is missing or not positive for {}. A 0 can be meant or forgotten.", listed(false)),
        &format!("{steps_de} Der Nachweis bleibt offen: Die Eingabe fehlt oder ist nicht positiv für {}. Eine 0 kann gemeint oder vergessen sein.", listed(true)),
    ));
    keys.iter().zip(&names).fold(open, |builder, (key, name)| {
        let path = semio_s_plugin_norm_compliance::design_case::input_path(&case.id, key, !case.text.contains_key(*key));
        builder.remedy(Remedy::advisory(SubjectRef::new(&case.id, path, loc(&format!("Input {}", name.en), &format!("Eingabe {}", name.de))), loc(&format!("Enter the input {}.", name.en), &format!("Die Eingabe {} eintragen.", name.de))))
    })
}

/// 🧮 Evaluate one case against its catalogue entry; a refusal yields a single open result that names the inputs.
pub fn evaluate_case(entry_id: &str, case: &Case) -> Vec<CheckResult> {
    let Some(e) = entry(entry_id) else {
        return vec![CheckResult::assess(format!("en1990.{entry_id}.unknown"), "EN 1990", ClauseId::new("EN 1990", "§0", "0"), subject(case), loc("Unknown catalogue entry", "Unbekannter Katalogeintrag"))
            .annex(case.annex)
            .evidence_only(CheckStatus::UnverifiedBasis).explanation(loc(&format!("No catalogue entry {entry_id}."), &format!("Kein Katalogeintrag {entry_id}."))).remedy(semio_s_plugin_norm_compliance::Remedy::advisory(subject(case), loc("Choose an existing catalogue entry.", "Einen vorhandenen Katalogeintrag wählen.")))
            .build()];
    };
    let cited: &[&str] = match e.id {
        "E90.02" => &["ndp.en1990.e90-02.1"],
        "E90.16" if case.annex == AnnexChoice::De => &["ndp.en1990.e90-16.1"],
        "E90.21" => &SN_CURVE_NDPS,
        "E90.24" => &["ndp.en1990.e90-24.1", "ndp.en1990.e90-24.2"],
        "E90.25" => &["ndp.en1990.e90-25.1", "ndp.en1990.e90-25.2"],
        "E90.26" => &["ndp.en1990.e90-26.1"],
        "E90.27" => &["ndp.en1990.e90-27.2", "ndp.en1990.e90-27.3"],
        "E90.28" => &["ndp.en1990.e90-28.1"],
        _ => &[],
    };
    let (evaluated, read) = semio_s_plugin_norm_compliance::record_ndp_reads(|| (e.eval)(case).map(|outcomes| (outcomes, case.open_combination(e.inputs))));
    let free: Vec<String> = evaluated.iter().flat_map(|(outcomes, _)| outcomes).filter(|outcome| outcome.registry_free).map(|outcome| outcome.key.clone()).collect();
    let base = |key: &str, en: &str, de: &str| {
        let mut builder = CheckResult::assess(format!("en1990.{}.{key}.{}", e.id.to_ascii_lowercase(), case.id), e.part, ClauseId::new("EN 1990", e.part, e.clause), subject(case), loc(en, de)).annex(case.annex);
        for id in cited.iter().chain(read.iter().filter(|_| !free.iter().any(|name| name == key))) {
            builder = builder.ndp(id);
        }
        builder
    };
    match evaluated {
        Err(refusal) => vec![refusal.row::<En1990Cases>(base("input", e.en, e.de), e.id, Some(&case.id))],
        Ok((outcomes, shared)) => outcomes
            .into_iter()
            .map(|o| {
                let title_en = format!("{} – {}", e.en, o.en);
                let title_de = format!("{} – {}", e.de, o.de);
                let (demand, capacity) = (Quantity::new(o.kind, o.demand), Quantity::new(o.kind, o.capacity));
                let builder = base(&o.key, &title_en, &title_de).explanation(loc(&o.steps, &o.steps_de));
                match o.mode {
                    Mode::Info => builder.informative(capacity).build(),
                    Mode::Notice if o.demand != 0.0 => builder.status(CheckStatus::Warning).build(),
                    Mode::Notice => leave_open(builder.status(CheckStatus::Pass), case, &o, &[]).build(),
                    Mode::Limit => {
                        let failing = !(o.demand <= o.capacity) || o.capacity <= 0.0;
                        let builder = builder.utilization(demand, capacity);
                        let builder = if failing {
                            builder.remedy(Remedy { applicable: false, ..Remedy::at_most(subject(case), demand, capacity, loc(&format!("Reduce the effect to at most the limit ({}).", o.key), &format!("Beanspruchung auf höchstens den Grenzwert begrenzen ({}).", o.key))) })
                        } else {
                            leave_open(builder, case, &o, &shared)
                        };
                        builder.build()
                    }
                    Mode::Minimum | Mode::Advisory => {
                        let failing = o.capacity < o.demand;
                        let builder = builder.minimum(capacity, demand);
                        let builder = if failing && o.mode == Mode::Minimum {
                            builder.remedy(Remedy { applicable: false, ..Remedy::at_least(subject(case), capacity, demand, loc(&format!("Increase the value to at least the required minimum ({}).", o.key), &format!("Wert auf mindestens den erforderlichen Wert erhöhen ({}).", o.key))) })
                        } else if failing {
                            builder.status(CheckStatus::Warning)
                        } else {
                            leave_open(builder, case, &o, &[])
                        };
                        builder.build()
                    }
                }
            })
            .collect(),
    }
}

/// 🔤 Compact numeric formatting for explanation text.
pub(super) fn f(x: f64) -> String {
    if x.abs() >= 1.0e5 || (x != 0.0 && x.abs() < 1.0e-3) { format!("{x:.4e}") } else { format!("{x:.4}") }
}

const DIM: QuantityKind = QuantityKind::Dimensionless;
const LEN: QuantityKind = QuantityKind::Length;

fn info(key: &str, en: &str, de: &str, value: f64, steps: String) -> Outcome {
    Outcome::info(key, en, de, DIM, value, steps)
}

//#region 🔖️BasisEntries
fn e90_01(c: &Case) -> R {
    let (group, steps, steps_de) = match c.s("use")? {
        "building" | "crane_runway" | "silo" | "tower" => (1.0, "buildings and building-like structures verify against Annex A1 (Tables A1.1-A1.2)", "Gebäude und gebäudeähnliche Tragwerke werden nach Anhang A1 nachgewiesen (Tabellen A1.1-A1.2)"),
        "bridge" | "footbridge" | "railway" => (2.0, "bridges verify against Annex A2 (Tables A2.1-A2.4)", "Brücken werden nach Anhang A2 nachgewiesen (Tabellen A2.1-A2.4)"),
        other => return Err(Refusal::new("value.use", &["use"], "The use “{value}” does not exist; enter building, crane_runway, silo, tower, bridge, footbridge or railway", "Die Nutzung „{value}“ gibt es nicht; building (Gebäude), crane_runway (Kranbahn), silo, tower (Turm), bridge (Brücke), footbridge (Fußgängerbrücke) oder railway (Eisenbahnbrücke) eingeben").with_value(other)),
    };
    Ok(vec![info("annex-group", "Applicable annex group (1 = A1, 2 = A2)", "Maßgebender Anhang (1 = A1, 2 = A2)", group, format!("{steps}; limit states EQU, STR, GEO, FAT, SLS enabled; UPL and HYD link to EN 1997")).steps_de(format!("{steps_de}; Grenzzustände EQU, STR, GEO, FAT und Gebrauchstauglichkeit; UPL und HYD siehe EN 1997"))])
}

fn e90_02(c: &Case) -> R {
    c.needs(&["cc", "rc"])?;
    let (cc, rc) = (f64::from(c.class("cc", 1, 3)?), f64::from(c.class("rc", 1, 3)?));
    let k = c.k_fi()?;
    let expected = reliability_class_of(c.annex, cc as u8).ok_or_else(|| outside("cc", 1.0, 3.0))?;
    let note = k_fi_note(c.annex, rc as u8).map_or_else(Default::default, |note| (format!(". {}", note.en), format!(". {}", note.de)));
    let mut out = vec![
        info("k-fi", "K_FI for the reliability class", "K_FI der Zuverlässigkeitsklasse", k, format!("K_FI(RC{}) = {} (Table B3){}", rc as u8, f(k), note.0)).steps_de(format!("K_FI(RC{}) = {} (Tabelle B3){}", rc as u8, f(k), note.1)),
        Outcome::notice("rc-vs-cc", "RC consistent with CC", "RC konsistent mit CC", DIM, (rc - expected).abs(), format!("RC{} against CC{} (Annex B.3){}", rc as u8, cc as u8, if rc == expected { String::new() } else { format!(": the recommended class RC{expected} is not met") })).steps_de(format!("RC{} gegenüber CC{} (Anhang B.3){}", rc as u8, cc as u8, if rc == expected { String::new() } else { format!(": Die empfohlene Klasse RC{expected} ist nicht eingehalten") })),
    ];
    if let Some(gamma_f) = c.opt("gamma_f") {
        out.push(info("gamma-f-eff", "Effective γ_F = K_FI · γ_F (unfavourable)", "Wirksames γ_F = K_FI · γ_F (ungünstig)", k * gamma_f, format!("{} · {} = {}", f(k), f(gamma_f), f(k * gamma_f))));
    }
    if let Some(declared) = c.opt("k_fi_declared") {
        out.push(Outcome::minimum("k-fi-declared", "Declared K_FI covers the table value", "Deklariertes K_FI deckt Tabellenwert ab", DIM, declared, k, format!("declared {} vs table {}", f(declared), f(k))).steps_de(format!("angegeben {} gegenüber Tabelle {}", f(declared), f(k))).resting_on(k_fi_note(c.annex, rc as u8)));
    }
    Ok(out)
}

fn positive(value: f64, name: &str) -> Result<(), Refusal> {
    if value.is_finite() && value > 0.0 { Ok(()) } else { Err(Refusal::out_of_range(name, (Bound::Excluded(0.0), Bound::Unbounded))) }
}

fn unknown_category(category: &str) -> Refusal {
    Refusal::new("value.psi-category", &["category"], "The action category “{value}” is not in the ψ tables", "Die Einwirkungskategorie „{value}“ steht nicht in den ψ-Tabellen").with_value(category)
}

fn outside(name: &str, lo: f64, hi: f64) -> Refusal {
    Refusal::out_of_range(name, lo..=hi)
}

fn non_negative(value: f64, name: &str) -> Result<(), Refusal> {
    if value < 0.0 { Err(Refusal::out_of_range(name, 0.0..)) } else { Ok(()) }
}

/// 🧱️ The product of the factors of a resistance: negative as soon as one factor is, so that two negative entries do not cancel out.
fn capacity_of(factors: &[f64]) -> f64 {
    let size: f64 = factors.iter().map(|factor| factor.abs()).product();
    if factors.iter().any(|factor| *factor < 0.0) { -size } else { size }
}

fn within(value: f64, lo: f64, hi: f64, name: &str) -> Result<(), Refusal> {
    if value >= lo && value <= hi { Ok(()) } else { Err(outside(name, lo, hi)) }
}

fn e90_03(c: &Case) -> R {
    let category = c.class("category", 1, 5)?;
    let (lo, hi) = design_working_life_indicative(c.annex, category).ok_or_else(|| outside("category", 1.0, 5.0))?;
    let mut out = vec![info("range-min", "Indicative design working life, lower bound [a]", "Indikative Nutzungsdauer, Untergrenze [a]", lo, format!("Table 2.1 category {category}")).steps_de(format!("Tabelle 2.1, Kategorie {category}")), info("range-max", "Indicative design working life, upper bound [a]", "Indikative Nutzungsdauer, Obergrenze [a]", hi, format!("Table 2.1 category {category}")).steps_de(format!("Tabelle 2.1, Kategorie {category}"))];
    if let Some(years) = c.opt("years") {
        non_negative(years, "years")?;
        out.push(Outcome::minimum("years-min", "Design working life above the category range", "Nutzungsdauer über Kategorieuntergrenze", DIM, years, lo, format!("{} a ≥ {} a", f(years), f(lo))));
        out.push(Outcome::limit("years-max", "Design working life within the category range", "Nutzungsdauer innerhalb der Kategorie", DIM, years, hi, format!("{} a ≤ {} a", f(years), f(hi))));
    }
    Ok(out)
}

fn e90_04(c: &Case) -> R {
    let years = c.n("years")?;
    non_negative(years, "years")?;
    Ok(vec![info("durability-period", "Period the durability measures must cover [a]", "Zeitraum der Dauerhaftigkeitsmaßnahmen [a]", years, "durability flag handed to EN 1992/1993/1995 environmental classes".into()).steps_de("Dauerhaftigkeitskennzeichen für die Umgebungsklassen von EN 1992/1993/1995")])
}

fn e90_05(c: &Case) -> R {
    c.needs(&["rc", "dsl", "il"])?;
    let rc = c.class("rc", 1, 3)?;
    let mut out = Vec::new();
    for (key, en, de) in [("dsl", "Design supervision level", "Entwurfsüberwachung"), ("il", "Inspection level", "Ausführungsüberwachung")] {
        let required = annex_b_level(c.annex, key, rc).ok_or_else(|| outside("rc", 1.0, 3.0))?;
        let provided = f64::from(c.class(key, 1, 3)?);
        let (name, level) = (key.to_uppercase(), f(provided));
        let unmet = provided < required;
        let steps = format!("{name} {level} vs recommended level {required} for RC{}{}", rc, if unmet { ": the recommended value is not met" } else { "" });
        let steps_de = format!("{name} {level} gegenüber empfohlener Stufe {required} für RC{}{}", rc, if unmet { ": Der empfohlene Wert ist nicht eingehalten" } else { "" });
        out.push(Outcome::advisory(key, en, de, DIM, provided, required, steps).steps_de(steps_de));
    }
    Ok(out)
}

fn e90_06(c: &Case) -> R {
    let mut out = Vec::new();
    let mut count = 0.0;
    for situation in c.s("situations")?.split(',').map(str::trim).filter(|s| !s.is_empty()) {
        let (word, equations, equations_de) = match situation {
            "persistent" => ("ständig", "6.10 or 6.10a/b (STR/GEO), Table A1.2(A) (EQU)", "6.10 oder 6.10a/b (STR/GEO), Tabelle A1.2(A) (EQU)"),
            "transient" => ("vorübergehend", "6.10 or 6.10a/b (STR/GEO), Table A1.2(A) (EQU)", "6.10 oder 6.10a/b (STR/GEO), Tabelle A1.2(A) (EQU)"),
            "accidental" => ("außergewöhnlich", "6.11b", "6.11b"),
            "seismic" => ("Erdbeben", "6.12b", "6.12b"),
            "fatigue" => ("Ermüdung", "6.4.5 with EN 1992/1993/1995 fatigue rules", "6.4.5 mit den Ermüdungsregeln von EN 1992/1993/1995"),
            other => return Err(Refusal::new("value.situation", &["situations"], "The design situation “{value}” does not exist; enter persistent, transient, accidental, seismic or fatigue", "Die Bemessungssituation „{value}“ gibt es nicht; persistent (ständig), transient (vorübergehend), accidental (außergewöhnlich), seismic (Erdbeben) oder fatigue (Ermüdung) eingeben").with_value(other)),
        };
        count += 1.0;
        out.push(info(&format!("situation-{situation}"), &format!("Design situation {situation}"), &format!("Bemessungssituation {word}"), count, equations.into()).steps_de(equations_de));
    }
    if count == 0.0 {
        return Err(Refusal::missing("situations"));
    }
    Ok(out)
}

fn e90_07(c: &Case) -> R {
    c.needs(&["variation", "origin", "spatial", "nature", "effect"])?;
    let mut bits = 0.0;
    for (key, left, right, shift) in [("variation", "permanent", "variable", 0), ("origin", "direct", "indirect", 2), ("spatial", "fixed", "free", 3), ("nature", "static", "dynamic", 4), ("effect", "favourable", "unfavourable", 5)] {
        let value = c.choice(key)?;
        let index = if key == "variation" && value == "accidental" { 2 } else if value == left { 0 } else if value == right { 1 } else { return Err(Refusal::not_offered(key, value)) };
        bits += f64::from(index << shift);
    }
    Ok(vec![info("class-bits", "Action class bit field", "Wirkungsklassen-Bitfeld", bits, "variation(0-1) | origin(2) | spatial(3) | nature(4) | effect(5)".into()).steps_de("Veränderlichkeit(0-1) | Ursprung(2) | räumlich(3) | Art(4) | Wirkung(5)")])
}

fn e90_08(c: &Case) -> R {
    c.needs(&["g_value_basis", "q_value_basis"])?;
    let mut out = Vec::new();
    let force = |id, en, de, value, steps| Outcome::info(id, en, de, QuantityKind::Force, value, steps);
    let given = |key| c.n(key).and_then(|value| {
        if value.is_finite() { Ok(value) } else { Err(Refusal::not_finite(key)) }
    });
    match c.choice("g_value_basis")? {
        "none" => {}
        "single-mean" => out.push(force("g-k", "Single characteristic permanent action G_k", "Einzelner charakteristischer Wert der ständigen Einwirkung G_k", given("g_mean")?,
            "§4.1.2(2)–(3): G_k equals the mean when the action variability is small and the structure is insensitive to that variability.".into()).steps_de("§4.1.2(2)–(3): G_k ist der Mittelwert, wenn die Einwirkung wenig streut und das Tragwerk auf diese Streuung unempfindlich ist.")),
        basis @ ("normal-bounds" | "prescribed-bounds") => {
            let (lower, upper, steps, steps_de) = if basis == "normal-bounds" {
                let mean = given("g_mean")?;
                let variation = given("v_g")?;
                non_negative(variation, "v_g")?;
                if mean == 0.0 && variation > 0.0 {
                    return Err(Refusal::new("value.mean-zero", &["g_mean"], "With a mean value of 0, a coefficient of variation gives no scatter; enter a mean value other than 0", "Bei einem Mittelwert von 0 ergibt ein Variationskoeffizient keine Streuung; einen Mittelwert ungleich 0 eingeben"));
                }
                let action = Dist::Normal { mean, sd: mean.abs() * variation };
                (action.fractile(0.05), action.fractile(0.95), "§4.1.2(4): 5% and 95% fractiles of the qualified Gaussian model.", "§4.1.2(4): 5-%- und 95-%-Fraktile der bestätigten Normalverteilung.")
            } else {
                (given("g_prescribed_lower")?, given("g_prescribed_upper")?, "§4.1.2(2): bounds supplied by the documented design basis.", "§4.1.2(2): Grenzwerte aus der dokumentierten Bemessungsgrundlage.")
            };
            if lower > upper {
                return Err(Refusal::new("value.bounds-order", &["g_prescribed_lower", "g_prescribed_upper"], "The lower characteristic value must not be greater than the upper one", "Der untere charakteristische Wert darf nicht größer als der obere sein"));
            }
            if !(lower.is_finite() && upper.is_finite()) {
                return Err(Refusal::inconsistent(&["g_mean", "v_g"]));
            }
            out.push(force("g-k-sup", "Upper characteristic permanent action G_k,sup", "Oberer charakteristischer Wert der ständigen Einwirkung G_k,sup", upper, steps.into()).steps_de(steps_de));
            out.push(force("g-k-inf", "Lower characteristic permanent action G_k,inf", "Unterer charakteristischer Wert der ständigen Einwirkung G_k,inf", lower, steps.into()).steps_de(steps_de));
        }
        other => return Err(Refusal::not_offered("g_value_basis", other)),
    }
    match c.choice("q_value_basis")? {
        "none" => {}
        "prescribed" => out.push(force("q-k", "Prescribed variable action Q_k", "Vorgegebene veränderliche Einwirkung Q_k", given("q_prescribed")?,
            "§4.1.2(7): project-supplied characteristic or nominal value.".into()).steps_de("§4.1.2(7): im Projekt vorgegebener charakteristischer Wert oder Nennwert.")),
        "annual-gumbel" => {
            let mean = given("q_mean")?;
            let cov = given("q_cov")?;
            let probability = given("q_probability")?;
            positive(mean, "q_mean")?;
            non_negative(cov, "q_cov")?;
            if !(probability > 0.0 && probability < 1.0) {
                return Err(Refusal::out_of_range("q_probability", (Bound::Excluded(0.0), Bound::Excluded(1.0))));
            }
            let value = annual_maximum_characteristic(mean, cov, probability);
            if !value.is_finite() {
                return Err(Refusal::inconsistent(&["q_mean", "q_cov"]));
            }
            out.push(force("q-k", "Characteristic variable action Q_k", "Charakteristische veränderliche Einwirkung Q_k", value,
                format!("Fractile of the qualified Gumbel annual maxima at probability {}.", f(probability))).steps_de(format!("Fraktile der bestätigten Gumbel-Verteilung der Jahresmaxima bei der Wahrscheinlichkeit {}.", f(probability))));
        }
        other => return Err(Refusal::not_offered("q_value_basis", other)),
    }
    if out.is_empty() {
        return Err(Refusal::new("choice.no-action", &["g_value_basis", "q_value_basis"], "Both are set to “no action”; choose a basis for at least one: {label}", "Beide stehen auf „keine Einwirkung“; für mindestens eine eine Grundlage wählen: {label}"));
    }
    Ok(out)
}

fn e90_09(c: &Case) -> R {
    let row = match c.text.get("category") {
        Some(category) => psi_lookup(c.annex, &c.psi_category(category)?).ok_or_else(|| unknown_category(category))?,
        None if !["psi0", "psi1", "psi2"].iter().any(|key| c.entered(key)) => return Err(Refusal::missing("category")),
        None => {
            c.needs(&["psi0", "psi1", "psi2"])?;
            for key in ["psi0", "psi1", "psi2"] {
                within(c.n(key)?, 0.0, 1.0, key)?;
            }
            PsiRow { psi_0: c.n("psi0")?, psi_1: c.n("psi1")?, psi_2: c.n("psi2")? }
        }
    };
    Ok(vec![
        info("psi0", "ψ0 (combination value)", "ψ0 (Kombinationswert)", row.psi_0, "Q_rep = ψ0 Q_k".into()),
        info("psi1", "ψ1 (frequent value)", "ψ1 (häufiger Wert)", row.psi_1, "Q_rep = ψ1 Q_k".into()),
        info("psi2", "ψ2 (quasi-permanent value)", "ψ2 (quasi-ständiger Wert)", row.psi_2, "Q_rep = ψ2 Q_k".into()),
    ])
}

fn e90_10(c: &Case) -> R {
    c.needs(&["x_k", "eta"])?;
    let (xk, eta) = (c.n("x_k")?, c.n("eta")?);
    let gamma_m = match (c.opt("gamma_m"), c.text.get("material").map(String::as_str)) {
        (Some(g), _) => g,
        (None, None) => return Err(Refusal::missing_any(&["gamma_m", "material"])),
        (None, Some("other")) => return Err(Refusal::missing("gamma_m")),
        (None, Some(material)) => ndp_lookup(c.annex, &format!("ndp.en1990.gM.{material}")).ok_or_else(|| Refusal::new("value.material", &["material"], "There is no partial factor for the material “{value}”; enter concrete, steel or timber, or other with a partial factor of your own", "Für den Werkstoff „{value}“ gibt es keinen Teilsicherheitsbeiwert; concrete (Beton), steel (Stahl) oder timber (Holz) eingeben oder other (anderer) mit eigenem Beiwert").with_value(material))?,
    };
    positive(gamma_m, "gamma_m")?;
    let xd = capacity_of(&[eta, xk]) / gamma_m;
    let mut out = vec![info("x-d", "Design property X_d = η X_k / γ_m", "Bemessungswert X_d = η X_k / γ_m", xd, format!("{} · {} / {} = {}", f(eta), f(xk), f(gamma_m), f(xd)))];
    if let Some(ed) = c.opt("e_d") {
        out.push(Outcome::magnitude("e-d-vs-x-d", "Demand within the design property", "Beanspruchung innerhalb des Bemessungswerts", DIM, ed, xd, format!("{} ≤ {}", f(ed), f(xd))).rests_on(c, &["e_d"]));
    }
    Ok(out)
}

fn e90_11(c: &Case) -> R {
    c.needs(&["a_nom", "delta_a"])?;
    let (nominal, delta) = (c.n("a_nom")?, c.n("delta_a")?.abs());
    Ok(vec![info("a-d-plus", "a_d = a_nom + Δa", "a_d = a_nom + Δa", nominal + delta, "6.4".into()), info("a-d-minus", "a_d = a_nom − Δa", "a_d = a_nom − Δa", nominal - delta, "6.4".into())])
}

fn e90_12(c: &Case) -> R {
    let analysis = c.s("analysis")?;
    if !matches!(analysis, "first-order" | "second-order" | "plastic" | "non-linear") {
        return Err(Refusal::new("value.analysis", &["analysis"], "The type of analysis “{value}” does not exist; enter first-order, second-order, plastic or non-linear", "Die Berechnungsart „{value}“ gibt es nicht; first-order (Theorie I. Ordnung), second-order (Theorie II. Ordnung), plastic (plastisch) oder non-linear (nichtlinear) eingeben").with_value(analysis));
    }
    let mut out = vec![info("analysis", "Analysis model flag (1 first-order, 2 second-order, 3 plastic, 4 non-linear)", "Berechnungsmodell (1 Theorie I, 2 Theorie II, 3 plastisch, 4 nichtlinear)", match analysis { "first-order" => 1.0, "second-order" => 2.0, "plastic" => 3.0, _ => 4.0 }, "α_cr limits of EN 1993-1-1, 5.2.1(3)".into()).steps_de("α_cr-Grenzen nach EN 1993-1-1, 5.2.1(3)")];
    if let Some(alpha) = c.opt("alpha_cr") {
        let (id, en, de) = match analysis {
            "plastic" => ("ndp.en1993.1-1.alpha-cr-first-order.plastic", "plastic analysis", "plastischer Berechnung"),
            "non-linear" => ("ndp.en1993.1-1.alpha-cr-first-order.plastic", "non-linear analysis", "nichtlinearer Berechnung"),
            _ => ("ndp.en1993.1-1.alpha-cr-first-order.elastic", "elastic analysis only", "ausschließlich elastischer Berechnung"),
        };
        let limit = ndp(c.annex, id);
        out.push(Outcome::advisory("alpha-cr", &format!("α_cr ≥ {limit} permits first-order theory with {en}"), &format!("α_cr ≥ {limit} erlaubt Theorie 1. Ordnung bei {de}"), DIM, alpha, limit, format!("α_cr = {}", f(alpha))));
        if alpha < 1.0 && alpha != 0.0 {
            out.push(Outcome::minimum("alpha-cr-buckling", "α_cr ≥ 1: the design load stays below the elastic critical load", "α_cr ≥ 1: Die Bemessungslast bleibt unter der idealen Verzweigungslast", DIM, alpha, 1.0, format!("α_cr = {}", f(alpha))).without_registry());
        }
    }
    Ok(out)
}

fn e90_14(_c: &Case) -> R {
    Ok(vec![info("limit-states", "Limit states EQU, STR, GEO, FAT (UPL, HYD link to EN 1997)", "Grenzzustände EQU, STR, GEO, FAT (UPL, HYD siehe EN 1997)", 4.0, "6.4.1 (6.1)-(6.4)".into())])
}

pub const BASIS_ENTRIES: &[Entry] = &[
    Entry { id: "E90.01", part: "§2.1", clause: "2.1", en: "Basic requirements", de: "Grundlegende Anforderungen", inputs: &["use"], eval: e90_01 },
    Entry { id: "E90.02", part: "Annex B", clause: "B3", en: "Consequence and reliability classes", de: "Schadensfolge- und Zuverlässigkeitsklassen", inputs: &["cc", "rc", "gamma_f", "k_fi_declared"], eval: e90_02 },
    Entry { id: "E90.03", part: "§2.3", clause: "Table 2.1", en: "Design working life", de: "Entwurfsnutzungsdauer", inputs: &["category", "years"], eval: e90_03 },
    Entry { id: "E90.04", part: "§2.4", clause: "2.4", en: "Durability", de: "Dauerhaftigkeit", inputs: &["years"], eval: e90_04 },
    Entry { id: "E90.05", part: "Annex B", clause: "B4-B5", en: "Design supervision and inspection levels", de: "Entwurfs- und Ausführungsüberwachung", inputs: &["rc", "dsl", "il"], eval: e90_05 },
    Entry { id: "E90.06", part: "§3.2", clause: "3.2", en: "Design situations", de: "Bemessungssituationen", inputs: &["situations"], eval: e90_06 },
    Entry { id: "E90.07", part: "§4.1.1", clause: "4.1.1", en: "Classification of actions", de: "Einwirkungsklassifikation", inputs: &["variation", "origin", "spatial", "nature", "effect"], eval: e90_07 },
    Entry { id: "E90.08", part: "§4.1.2", clause: "4.1.2", en: "Characteristic values", de: "Charakteristische Werte", inputs: &["g_value_basis", "g_mean", "v_g", "g_prescribed_lower", "g_prescribed_upper", "q_value_basis", "q_mean", "q_cov", "q_probability", "q_prescribed"], eval: e90_08 },
    Entry { id: "E90.09", part: "§4.1.3", clause: "4.1.3", en: "Other representative values", de: "Weitere repräsentative Werte", inputs: &["category", "altitude", "psi0", "psi1", "psi2"], eval: e90_09 },
    Entry { id: "E90.10", part: "§4.2", clause: "4.2", en: "Material properties", de: "Materialeigenschaften", inputs: &["x_k", "eta", "gamma_m", "material", "e_d"], eval: e90_10 },
    Entry { id: "E90.11", part: "§4.3", clause: "4.3", en: "Geometrical data", de: "Geometrische Größen", inputs: &["a_nom", "delta_a"], eval: e90_11 },
    Entry { id: "E90.12", part: "§5.1", clause: "5.1.1-5.1.4", en: "Structural analysis models", de: "Berechnungsmodelle", inputs: &["analysis", "alpha_cr"], eval: e90_12 },
    Entry { id: "E90.13", part: "§5.2", clause: "5.2", en: "Design assisted by testing", de: "Versuchsgestützte Bemessung", inputs: &["n", "mean", "v", "v_known", "dist", "eta_d", "gamma_m", "pairs", "v_rt", "g_rt_mean"], eval: e90_30 },
    Entry { id: "E90.14", part: "§6.4.1", clause: "6.4.1", en: "Limit state definitions", de: "Definition der Grenzzustände", inputs: &[], eval: e90_14 },
];
//#endregion 🔖️BasisEntries

//#region 🔖️ActionEntries
fn e90_20(c: &Case) -> R {
    c.needs(&["gamma_f", "gamma_sd", "gamma_m", "gamma_rd", "f_rep", "x_k", "eta", "a_d"])?;
    let (gamma_f, gamma_sd, gamma_m, gamma_rd) = (c.n("gamma_f")?, c.n("gamma_sd")?, c.n("gamma_m")?, c.n("gamma_rd")?);
    positive(gamma_m, "gamma_m")?;
    positive(gamma_rd, "gamma_rd")?;
    positive(gamma_sd, "gamma_sd")?;
    let (f_rep, x_k, eta, a_d) = (c.n("f_rep")?, c.n("x_k")?, c.n("eta")?, c.n("a_d")?);
    let gamma_total = gamma_f * gamma_sd;
    let e_d = gamma_total * f_rep;
    let x_d = capacity_of(&[eta, x_k]) / gamma_m;
    let r_d = capacity_of(&[a_d, x_d]) / gamma_rd;
    Ok(vec![
        info("gamma-F", "γ_F = γ_f · γ_Sd", "γ_F = γ_f · γ_Sd", gamma_total, format!("{} · {}", f(gamma_f), f(gamma_sd))),
        info("e-d", "E_d = γ_F F_rep", "E_d = γ_F F_rep", e_d, format!("{} · {}", f(gamma_total), f(f_rep))),
        info("x-d", "X_d = η X_k / γ_m", "X_d = η X_k / γ_m", x_d, format!("{} · {} / {}", f(eta), f(x_k), f(gamma_m))),
        Outcome::magnitude("verification", "E_d ≤ R_d", "E_d ≤ R_d", DIM, e_d, r_d, format!("E_d = {}, R_d = {}", f(e_d), f(r_d))).rests_on(c, &["gamma_f", "f_rep"]),
    ])
}

/// 📜️ The rows `first:second` of a list input; `form` names both numbers in the refusal of a row.
fn parse_pairs(key: &str, form: &str, text: &str) -> Result<Vec<(f64, f64)>, Refusal> {
    let number = |text: &str| text.trim().parse::<f64>().ok();
    let rows = text
        .split(';')
        .map(str::trim)
        .filter(|row| !row.is_empty())
        .map(|row| {
            let pair = row.split_once(':').and_then(|(first, second)| Some((number(first)?, number(second)?)));
            pair.ok_or_else(|| Refusal::row_form(key, row, form))
        })
        .collect::<Result<Vec<_>, _>>()?;
    if rows.is_empty() { Err(Refusal::missing(key)) } else { Ok(rows) }
}

fn e90_21(c: &Case) -> R {
    c.needs(&["spectrum", "delta_sigma_c", "gamma_mf", "gamma_ff"])?;
    let spectrum = parse_pairs("spectrum", "range:cycles", c.s("spectrum")?)?;
    non_negative(spectrum.iter().map(|(range, cycles)| range.min(*cycles)).fold(0.0, f64::min), "spectrum")?;
    for key in ["delta_sigma_c", "gamma_mf", "gamma_ff"] {
        positive(c.n(key)?, key)?;
    }
    let (delta_c, gamma_ff) = (c.n("delta_sigma_c")? / c.n("gamma_mf")?, c.n("gamma_ff")?);
    let scaled: Vec<(f64, f64)> = spectrum.iter().map(|(range, cycles)| (range * gamma_ff, *cycles)).collect();
    let damage = miner_damage(&scaled, delta_c);
    let mut sum = Outcome::limit("miner", "Palmgren-Miner damage Σ n_i/N_i ≤ 1", "Palmgren-Miner-Schädigung Σ n_i/N_i ≤ 1", DIM, damage, 1.0, format!("{} rows, Δσ_C/γ_Mf = {}, damage = {}", scaled.len(), f(delta_c), f(damage))).steps_de(format!("{} Zeilen, Δσ_C/γ_Mf = {}, Schädigung = {}", scaled.len(), f(delta_c), f(damage)));
    if spectrum.iter().any(|(range, cycles)| *range == 0.0 || *cycles == 0.0) {
        sum.open.push("spectrum");
    }
    Ok(vec![sum])
}

pub const ACTION_ENTRIES: &[Entry] = &[
    Entry { id: "E90.20", part: "§6.3", clause: "6.3.1-6.3.2", en: "Partial factors and design values", de: "Teilsicherheitsbeiwerte und Bemessungswerte", inputs: &["gamma_f", "gamma_sd", "gamma_m", "gamma_rd", "f_rep", "x_k", "eta", "a_d"], eval: e90_20 },
    Entry { id: "E90.21", part: "§6.4.5", clause: "6.4.5", en: "Fatigue limit state (Palmgren-Miner)", de: "Ermüdungsgrenzzustand (Palmgren-Miner)", inputs: &["spectrum", "delta_sigma_c", "gamma_mf", "gamma_ff"], eval: e90_21 },
];
//#endregion 🔖️ActionEntries

//#region 🔖️CombinationEntries
/// ➖️ An effect next to a resistance, 0 when every combination acts the other way (its reversal is a row of its own), or the plain value without a resistance.
fn limit_or_info(key: &str, en: &str, de: &str, value: f64, r_d: Option<f64>, steps: String) -> Outcome {
    match r_d {
        Some(r) => Outcome::limit(key, en, de, DIM, value.max(0.0), r, steps),
        None => info(key, en, de, value, steps),
    }
}

/// ➖️ The effect against the main direction (uplift) next to the same resistance; none without a resistance or without a reversal.
fn reversed(ctx: &Context, actions: &[Action], equation: Equation, (key, en, de): (&str, &str, &str), r_d: Option<f64>) -> Result<Option<Outcome>, Refusal> {
    let Some(r_d) = r_d else { return Ok(None) };
    Ok(governing_dir(ctx, actions, equation, -1.0)?
        .0
        .filter(|combination| combination.total() < 0.0)
        .map(|combination| Outcome::magnitude(&format!("{key}-min"), &format!("{en} – effect reversal (minimum)"), &format!("{de} – Vorzeichenwechsel (Minimum)"), DIM, combination.total(), r_d, combination.describe()).steps_de(combination.describe_de())))
}

fn envelope(ctx: &Context, actions: &[Action], equation: Equation) -> Result<Option<Combination>, Refusal> {
    Ok(governing_dir(ctx, actions, equation, 1.0)?.0)
}

fn e90_15(c: &Case) -> R {
    c.needs(&["actions", "structure", "rc", "t_d"])?;
    let ctx = c.context(FactorSet::EquA)?;
    let actions = c.lasting_actions()?;
    let t_d = c.n("t_d")?;
    let worst = envelope(&ctx, &actions, Equation::E610)?.ok_or_else(|| Refusal::missing("actions"))?;
    let mut out = vec![
        info("e-dst", "E_d,dst (destabilising)", "E_d,dst (destabilisierend)", worst.unfavourable, worst.describe()).steps_de(worst.describe_de()),
        info("e-stb", "E_d,stb (stabilising)", "E_d,stb (stabilisierend)", worst.stabilising(), "γG,inf on permanent actions whose effect relieves, variable actions never stabilise".into()).steps_de("γG,inf auf ständige Einwirkungen mit entlastender Wirkung, veränderliche Einwirkungen stabilisieren nie"),
        Outcome::limit("equ", "E_d,dst ≤ E_d,stb + T_d", "E_d,dst ≤ E_d,stb + T_d", DIM, worst.unfavourable, worst.stabilising() + t_d, format!("{} ≤ {} + {}", f(worst.unfavourable), f(worst.stabilising()), f(t_d))),
    ];
    if let Some(low) = reversed_equilibrium(&ctx, &actions)? {
        out.push(Outcome::limit("equ-min", "Equilibrium against the reversed effect: E_d,dst ≤ E_d,stb + T_d", "Lagesicherheit gegen die umgekehrte Wirkung: E_d,dst ≤ E_d,stb + T_d", DIM, -low.unfavourable, low.favourable + t_d, low.describe()).steps_de(low.describe_de()));
    }
    if t_d > 0.0 {
        let alternative = envelope(&c.context(FactorSet::StrB)?, &actions, Equation::E610)?.ok_or_else(|| Refusal::missing("actions"))?;
        out.push(Outcome::limit("equ-set-b", "E_d,dst ≤ E_d,stb + T_d with the Set B factors (resistance involved, A1.2(A) note)", "E_d,dst ≤ E_d,stb + T_d mit den Beiwerten der Reihe B (Widerstand beteiligt, Hinweis zu A1.2(A))", DIM, alternative.unfavourable, alternative.stabilising() + t_d, format!("{} ≤ {} + {}", f(alternative.unfavourable), f(alternative.stabilising()), f(t_d))));
    }
    Ok(out)
}

fn resistance(c: &Case) -> Option<f64> {
    c.opt("r_d")
}

fn e90_16(c: &Case) -> R {
    c.needs(&["actions", "structure", "rc", "set"])?;
    let set = match c.choice("set")? {
        "B" => FactorSet::StrB,
        "C" => FactorSet::GeoC,
        "C-geo2" => FactorSet::Geo2,
        other => return Err(Refusal::not_offered("set", other)),
    };
    let ctx = c.context(set)?;
    let actions = c.lasting_actions()?;
    let r_d = resistance(c);
    let mut out = Vec::new();
    let worst = envelope(&ctx, &actions, Equation::E610)?.ok_or_else(|| Refusal::missing("actions"))?;
    out.push(limit_or_info("e610", "Eq. 6.10 governing", "Gl. 6.10 maßgebend", worst.total(), r_d, worst.describe()).steps_de(worst.describe_de()));
    out.extend(reversed(&ctx, &actions, Equation::E610, ("e610", "Eq. 6.10 governing", "Gl. 6.10 maßgebend"), r_d)?);
    if offers_610ab(c.annex, ctx.domain) && set == FactorSet::StrB {
        let (wa, wb) = (envelope(&ctx, &actions, Equation::E610a)?.ok_or_else(|| Refusal::missing("actions"))?, envelope(&ctx, &actions, Equation::E610b)?.ok_or_else(|| Refusal::missing("actions"))?);
        out.push(limit_or_info("e610a", "Eq. 6.10a governing", "Gl. 6.10a maßgebend", wa.total(), r_d, wa.describe()).steps_de(wa.describe_de()));
        out.push(limit_or_info("e610b", "Eq. 6.10b governing", "Gl. 6.10b maßgebend", wb.total(), r_d, wb.describe()).steps_de(wb.describe_de()));
        out.extend(reversed(&ctx, &actions, Equation::E610a, ("e610a", "Eq. 6.10a governing", "Gl. 6.10a maßgebend"), r_d)?);
        out.extend(reversed(&ctx, &actions, Equation::E610b, ("e610b", "Eq. 6.10b governing", "Gl. 6.10b maßgebend"), r_d)?);
        out.push(limit_or_info("e610ab", "max(6.10a, 6.10b)", "max(6.10a, 6.10b)", wa.total().max(wb.total()), r_d, "E_d = max(6.10a, 6.10b)".into()));
    }
    if c.annex == AnnexChoice::De && set == FactorSet::StrB && actions.iter().filter(|a| a.class == ActionClass::Variable && a.value > 0.0).count() > 1 {
        let g: f64 = actions.iter().filter(|a| matches!(a.class, ActionClass::Permanent) && a.value > 0.0).map(|a| a.value).sum();
        let p: f64 = actions.iter().filter(|a| a.class == ActionClass::Prestress && a.value > 0.0).map(|a| a.value).sum();
        let adverse = || actions.iter().filter(|a| a.class == ActionClass::Variable && a.value > 0.0);
        let q: f64 = adverse().filter(|a| a.group.is_empty() || traffic_group(&a.category).is_some() || !adverse().any(|other| other.group == a.group && other.value > a.value)).map(|a| a.value).sum();
        let (g_sup, _) = gamma_g(c.annex, ctx.domain, FactorSet::StrB);
        out.push(limit_or_info("simplified", "NA-DE simplified rule γG ΣG + 1.35 ΣQ", "NA-DE vereinfachte Regel γG ΣG + 1,35 ΣQ", ctx.k_fi * (g_sup * g + ndp(c.annex, "ndp.en1990.simplified.gq") * q) + gamma_p(c.annex, false) * p, r_d, "NA-DE simplified rule on the adverse permanent, prestressing and variable actions (unverified NDP)".into()).steps_de("vereinfachte NA-DE-Regel für die ungünstigen ständigen, Vorspann- und veränderlichen Einwirkungen (ungeprüfter NDP)"));
    }
    Ok(out)
}

fn e90_17(c: &Case) -> R {
    c.needs(&["actions", "structure", "lead_psi"])?;
    let mut ctx = c.unfactored_context()?;
    ctx.accidental_leading_psi1 = c.choice("lead_psi")? == "psi1";
    let actions = c.actions()?;
    let (worst, count) = governing_dir(&ctx, &actions, Equation::E611b, 1.0)?;
    let worst = worst.ok_or_else(|| Refusal::new("value.action-class", &["actions"], "The accidental combination needs an accidental action (class A)", "Die außergewöhnliche Kombination braucht eine außergewöhnliche Einwirkung (Klasse A)"))?;
    let mut out = vec![limit_or_info("6.11b", "Eq. 6.11b governing", "Gl. 6.11b maßgebend", worst.total(), resistance(c), worst.describe()).steps_de(worst.describe_de()), info("branches", "Number of generated combinations", "Anzahl erzeugter Kombinationen", count as f64, "one per A_d and leading variable".into()).steps_de("eine je A_d und Leiteinwirkung")];
    out.extend(reversed(&ctx, &actions, Equation::E611b, ("6.11b", "Eq. 6.11b governing", "Gl. 6.11b maßgebend"), resistance(c))?);
    Ok(out)
}

fn e90_18(c: &Case) -> R {
    c.needs(&["actions", "structure"])?;
    let ctx = c.unfactored_context()?;
    let actions = c.actions()?;
    let worst = envelope(&ctx, &actions, Equation::E612b)?.ok_or_else(|| Refusal::new("value.action-class", &["actions"], "The seismic combination needs a seismic action (class E)", "Die Erdbebenkombination braucht eine Erdbebeneinwirkung (Klasse E)"))?;
    let mut out = vec![limit_or_info("6.12b", "Eq. 6.12b governing", "Gl. 6.12b maßgebend", worst.total(), resistance(c), worst.describe()).steps_de(worst.describe_de())];
    out.extend(reversed(&ctx, &actions, Equation::E612b, ("6.12b", "Eq. 6.12b governing", "Gl. 6.12b maßgebend"), resistance(c))?);
    Ok(out)
}

fn e90_19(c: &Case) -> R {
    c.needs(&["actions", "structure"])?;
    let ctx = c.unfactored_context()?;
    let actions = c.lasting_actions()?;
    let mut out = Vec::new();
    for (equation, key, limit_key, en, de) in [
        (Equation::Characteristic, "6.14b", "cd_char", "Eq. 6.14b characteristic", "Gl. 6.14b charakteristisch"),
        (Equation::Frequent, "6.15b", "cd_freq", "Eq. 6.15b frequent", "Gl. 6.15b häufig"),
        (Equation::QuasiPermanent, "6.16b", "cd_qp", "Eq. 6.16b quasi-permanent", "Gl. 6.16b quasi-ständig"),
    ] {
        let worst = envelope(&ctx, &actions, equation)?.ok_or_else(|| Refusal::missing("actions"))?;
        out.push(limit_or_info(key, en, de, worst.total(), c.opt(limit_key), worst.describe()).steps_de(worst.describe_de()));
        out.extend(reversed(&ctx, &actions, equation, (key, en, de), c.opt(limit_key))?);
    }
    Ok(out)
}

fn e90_23(c: &Case) -> R {
    c.needs(&["structure", "category"])?;
    let (domain, category) = (c.domain()?, c.s("category")?);
    psi_entry_of(category).ok_or_else(|| unknown_category(category))?;
    let mut out = Vec::new();
    for (set, key, title) in [(FactorSet::EquA, "equ", "EQU"), (FactorSet::StrB, "str", "STR"), (FactorSet::GeoC, "geo", "GEO")] {
        let (sup, inf) = gamma_g(c.annex, domain, set);
        out.push(info(&format!("{key}-g-sup"), &format!("{title} γG,sup"), &format!("{title} γG,sup"), sup, format!("Table {}", set.label(domain))).steps_de(format!("Tabelle {}", set.label(domain))));
        out.push(info(&format!("{key}-g-inf"), &format!("{title} γG,inf"), &format!("{title} γG,inf"), inf, format!("Table {}", set.label(domain))).steps_de(format!("Tabelle {}", set.label(domain))));
        let q = gamma_q(c.annex, domain, set, category);
        out.push(info(&format!("{key}-q"), &format!("{title} γQ"), &format!("{title} γQ"), q, format!("Table {}", set.label(domain))).steps_de(format!("Tabelle {}", set.label(domain))));
    }
    out.push(info("xi", "ξ (Eq. 6.10b)", "ξ (Gl. 6.10b)", xi(c.annex, domain), "NA-DE offers Eq. 6.10 only".into()).steps_de("Der deutsche Anhang verwendet nur Gl. 6.10"));
    Ok(out)
}

pub const COMBINATION_ENTRIES: &[Entry] = &[
    Entry { id: "E90.15", part: "§6.4.2", clause: "6.5-6.8", en: "Equilibrium EQU", de: "Lagesicherheit EQU", inputs: &["actions", "structure", "rc", "t_d", "altitude"], eval: e90_15 },
    Entry { id: "E90.16", part: "§6.4.3.2", clause: "6.10", en: "Fundamental combination STR/GEO", de: "Grundkombination STR/GEO", inputs: &["actions", "structure", "rc", "set", "r_d", "altitude"], eval: e90_16 },
    Entry { id: "E90.17", part: "§6.4.3.3", clause: "6.11b", en: "Accidental combination", de: "Außergewöhnliche Kombination", inputs: &["actions", "structure", "lead_psi", "r_d", "altitude"], eval: e90_17 },
    Entry { id: "E90.18", part: "§6.4.3.4", clause: "6.12b", en: "Seismic combination", de: "Erdbebenkombination", inputs: &["actions", "structure", "r_d", "altitude"], eval: e90_18 },
    Entry { id: "E90.19", part: "§6.5.3", clause: "6.14b-6.16b", en: "Serviceability combinations", de: "Gebrauchstauglichkeitskombinationen", inputs: &["actions", "structure", "altitude", "cd_char", "cd_freq", "cd_qp"], eval: e90_19 },
    Entry { id: "E90.23", part: "Annex A1/A2", clause: "A1.2, A2.4", en: "Partial factor sets", de: "Teilsicherheitsbeiwertsätze", inputs: &["structure", "category"], eval: e90_23 },
];
//#endregion 🔖️CombinationEntries

//#region 🔖️AnnexEntries
fn psi_outcomes(c: &Case, prefix: &str, table: &str) -> R {
    let row_of = |category: &str| psi_entry_of(category).ok_or_else(|| unknown_category(category));
    let category = c.s("category")?;
    let entry = row_of(category)?;
    if !entry.table.starts_with(table) {
        let table = entry.table;
        return Err(Refusal::new("value.category-annex", &["category"], format!("The action category “{{value}}” belongs to Table {table}, not to Annex {prefix}"), format!("Die Einwirkungskategorie „{{value}}“ gehört zu Tabelle {table}, nicht zu Anhang {prefix}")).with_value(category));
    }
    let entry = row_of(&c.psi_category(category)?)?;
    let row = entry.row(c.annex);
    Ok(vec![
        info("psi0", "ψ0", "ψ0", row.psi_0, format!("{} Table {}", entry.label_en, entry.table)).steps_de(format!("{} Tabelle {}", entry.label_de, entry.table)),
        info("psi1", "ψ1", "ψ1", row.psi_1, format!("{} Table {}", entry.label_en, entry.table)).steps_de(format!("{} Tabelle {}", entry.label_de, entry.table)),
        info("psi2", "ψ2", "ψ2", row.psi_2, format!("{} Table {}", entry.label_en, entry.table)).steps_de(format!("{} Tabelle {}", entry.label_de, entry.table)),
    ])
}

fn e90_22(c: &Case) -> R {
    psi_outcomes(c, "A1", "A1")
}

fn e90_25(c: &Case) -> R {
    psi_outcomes(c, "A2", "A2")
}

fn e90_24(c: &Case) -> R {
    const DEFLECTION: &[&str] = &["span", "cantilever", "w_c", "w1", "w2", "w3"];
    let [deflection, vibration, drift, storey_drift] = c.groups([(DEFLECTION, &[]), (&["f1"], &["f_min"]), (&["u", "h_total"], &[]), (&["u_storey", "h_storey"], &[])])?;
    if !(deflection || vibration || drift || storey_drift) {
        c.needs(DEFLECTION)?;
    }
    for key in ["span", "ratio_net", "ratio_w3", "drift_ratio", "storey_ratio"] {
        c.opt(key).map_or(Ok(()), |value| positive(value, key))?;
    }
    let mut out = Vec::new();
    if deflection {
        let span = c.n("span")? * if c.n("cantilever")? > 0.5 { 2.0 } else { 1.0 };
        let (wc, w1, w2, w3) = (c.n("w_c")?, c.n("w1")?, c.n("w2")?, c.n("w3")?);
        let w_tot = w1 + w2 + w3;
        let w_net = governing_net_deflection(w1 + w2 - wc, w3);
        let (relief, relief_de) = if w_net == w1 + w2 - wc + w3 { ("", "") } else { ("; the state without w3 governs", "; der Zustand ohne w3 ist maßgebend") };
        let (net_id, w3_id) = ("ndp.en1990.sls.w_net.ratio", "ndp.en1990.sls.w3.ratio");
        let (ratio_net, ratio_w3) = (c.limit("ratio_net", net_id), c.limit("ratio_w3", w3_id));
        out.extend([
            info("w-tot", "w_tot = w1 + w2 + w3 [mm]", "w_tot = w1 + w2 + w3 [mm]", w_tot, format!("{} + {} + {}", f(w1), f(w2), f(w3))),
            Outcome::magnitude("w-net-fin", "w_net,fin ≤ L/ratio [mm]", "w_net,fin ≤ L/Faktor [mm]", LEN, w_net, span * 1000.0 / ratio_net, format!("w_net,fin = w_tot − w_c = {}; L = {} m, L/{}{relief}", f(w_net), f(span), f(ratio_net))).steps_de(format!("w_net,fin = w_tot − w_c = {}; L = {} m, L/{}{relief_de}", f(w_net), f(span), f(ratio_net))).registry_limit(c, "ratio_net", net_id).rests_on(c, &["w1", "w3"]),
            Outcome::magnitude("w-3", "w3 ≤ L/ratio [mm]", "w3 ≤ L/Faktor [mm]", LEN, w3, span * 1000.0 / ratio_w3, format!("w3 = {}; L/{}", f(w3), f(ratio_w3))).registry_limit(c, "ratio_w3", w3_id).rests_on(c, &["w3"]),
        ]);
    }
    if vibration {
        let (f1, id) = (c.n("f1")?, "ndp.en1990.sls.floor_frequency_hz");
        let f_min = c.limit("f_min", id);
        out.push(Outcome::minimum("vibration", "Natural frequency f1 ≥ f_min [Hz]", "Eigenfrequenz f1 ≥ f_min [Hz]", DIM, f1, f_min, format!("f1 = {} Hz vs {} Hz", f(f1), f(f_min))).steps_de(format!("f1 = {} Hz gegenüber {} Hz", f(f1), f(f_min))).registry_limit(c, "f_min", id).positive_bound(c, "f_min"));
    }
    if drift {
        let (u, height, id) = (c.n("u")?, c.n("h_total")?, "ndp.en1990.sls.frame_drift.ratio");
        let ratio = c.limit("drift_ratio", id);
        out.push(Outcome::magnitude("drift", "Horizontal displacement u ≤ H/ratio [mm]", "Horizontalverschiebung u ≤ H/Faktor [mm]", LEN, u, height * 1000.0 / ratio, format!("u = {} mm, H/{} = {} mm", f(u), f(ratio), f(height * 1000.0 / ratio))).registry_limit(c, "drift_ratio", id).rests_on(c, &["u"]));
    }
    if storey_drift {
        let (drift, storey, id) = (c.n("u_storey")?, c.n("h_storey")?, "ndp.en1990.sls.storey_drift.ratio");
        let ratio = c.limit("storey_ratio", id);
        out.push(Outcome::magnitude("storey-drift", "Storey drift u_i ≤ h_i/ratio [mm]", "Stockwerksverschiebung u_i ≤ h_i/Faktor [mm]", LEN, drift, storey * 1000.0 / ratio, format!("u_i = {} mm, h_i/{} = {} mm", f(drift), f(ratio), f(storey * 1000.0 / ratio))).registry_limit(c, "storey_ratio", id).rests_on(c, &["u_storey"]));
    }
    Ok(out)
}

fn e90_26(c: &Case) -> R {
    c.needs(&["actions", "rc"])?;
    let actions = c.lasting_actions()?;
    let r_d = resistance(c);
    let mut out = Vec::new();
    for (set, key, title) in [(FactorSet::StrB, "str", "STR"), (FactorSet::GeoC, "geo", "GEO set C")] {
        let ctx = c.context_in(Domain::Bridge, set)?;
        let worst = envelope(&ctx, &actions, Equation::E610)?.ok_or_else(|| Refusal::missing("actions"))?;
        let (key, en, de) = (format!("{key}-e610"), format!("{title} Eq. 6.10 governing"), format!("{title} Gl. 6.10 maßgebend"));
        out.push(limit_or_info(&key, &en, &de, worst.total(), r_d, worst.describe()).steps_de(worst.describe_de()));
        out.extend(reversed(&ctx, &actions, Equation::E610, (key.as_str(), en.as_str(), de.as_str()), r_d)?);
    }
    let ctx = c.context_in(Domain::Bridge, FactorSet::EquA)?;
    let worst = envelope(&ctx, &actions, Equation::E610)?.ok_or_else(|| Refusal::missing("actions"))?;
    out.push(info("equ-net", "EQU net destabilising effect", "EQU resultierende destabilisierende Wirkung", worst.net(), worst.describe()).steps_de(worst.describe_de()));
    let mut groups: Vec<&str> = actions.iter().map(|a| a.group.as_str()).filter(|g| !g.is_empty()).collect();
    groups.sort_unstable();
    groups.dedup();
    out.push(info("exclusive-groups", "Mutually exclusive traffic groups", "Sich ausschließende Verkehrsgruppen", groups.len() as f64, groups.join(",")));
    Ok(out)
}

fn e90_27(c: &Case) -> R {
    const CRITERIA: &[&str] = &["acc_v", "acc_h", "deck_acc", "twist", "deflection"];
    if !CRITERIA.iter().any(|key| c.entered(key)) {
        return Err(Refusal::missing_any(CRITERIA));
    }
    c.groups([(&["acc_v"], &["acc_v_limit"]), (&["acc_h", "crowd"], &["acc_h_limit"]), (&["twist", "v_kmh"], &[]), (&["deflection", "span"], &["deflection_ratio"])])?;
    let mut out = Vec::new();
    if let Some(a) = c.opt("acc_v") {
        let id = "ndp.en1990.a2.footbridge.acc_v";
        let limit = c.limit("acc_v_limit", id);
        out.push(Outcome::magnitude("acc-v", "Vertical acceleration [m/s²]", "Vertikale Beschleunigung [m/s²]", QuantityKind::Acceleration, a, limit, format!("a_v = {} vs {}", f(a), f(limit))).steps_de(format!("a_v = {} gegenüber {}", f(a), f(limit))).registry_limit(c, "acc_v_limit", id).rests_on(c, &["acc_v"]));
    }
    if let Some(a) = c.opt("acc_h") {
        let id = if c.n("crowd")? > 0.5 { "ndp.en1990.a2.footbridge.acc_h_crowd" } else { "ndp.en1990.a2.footbridge.acc_h" };
        let limit = c.limit("acc_h_limit", id);
        out.push(Outcome::magnitude("acc-h", "Horizontal acceleration [m/s²]", "Horizontale Beschleunigung [m/s²]", QuantityKind::Acceleration, a, limit, format!("a_h = {} vs {}", f(a), f(limit))).steps_de(format!("a_h = {} gegenüber {}", f(a), f(limit))).registry_limit(c, "acc_h_limit", id).rests_on(c, &["acc_h"]));
        out.push(info("lock-in-trigger", "Lock-in trigger acceleration [m/s²]", "Lock-in-Auslöser [m/s²]", ndp(c.annex, "ndp.en1990.a2.footbridge.lock_in"), "horizontal lateral synchronisation".into()).steps_de("horizontale seitliche Synchronisation"));
    }
    if let Some(a) = c.opt("deck_acc") {
        let limit = if c.choice("track")? == "slab" { ndp(c.annex, "ndp.en1990.a2.rail.acc_slab") } else { ndp(c.annex, "ndp.en1990.a2.rail.acc_ballast") };
        out.push(Outcome::magnitude("deck-acc", "Rail deck acceleration [m/s²]", "Gleisträger-Beschleunigung [m/s²]", QuantityKind::Acceleration, a, limit, format!("a = {} vs {}", f(a), f(limit))).steps_de(format!("a = {} gegenüber {}", f(a), f(limit))).rests_on(c, &["deck_acc"]));
    }
    if let Some(t) = c.opt("twist") {
        let v = c.n("v_kmh")?;
        let limit = if v <= ndp(c.annex, "ndp.en1990.a2.rail.twist_speed_1") { ndp(c.annex, "ndp.en1990.a2.rail.twist_120") } else if v <= ndp(c.annex, "ndp.en1990.a2.rail.twist_speed_2") { ndp(c.annex, "ndp.en1990.a2.rail.twist_200") } else { ndp(c.annex, "ndp.en1990.a2.rail.twist_max") };
        out.push(Outcome::magnitude("twist", "Deck twist per 3 m [mm]", "Verwindung je 3 m [mm]", LEN, t, limit, format!("t = {} mm/3 m vs {} (v = {} km/h)", f(t), f(limit), f(v))).steps_de(format!("t = {} mm/3 m gegenüber {} (v = {} km/h)", f(t), f(limit), f(v))).rests_on(c, &["twist"]));
    }
    if let Some(delta) = c.opt("deflection") {
        let span = c.n("span")?;
        let id = "ndp.en1990.a2.rail.deflection.ratio";
        let (ratio, standard) = (c.limit("deflection_ratio", id), ndp(c.annex, id));
        let lenient = (ratio > 0.0 && ratio < standard).then(|| loc(&format!("The check stays open: the entered limit L/{} is more lenient than L/{} for rail bridges.", f(ratio), f(standard)), &format!("Der Nachweis bleibt offen: Die eingetragene Grenze L/{} ist nachgiebiger als L/{} für Eisenbahnbrücken.", german_steps(&f(ratio)), german_steps(&f(standard)))));
        out.push(Outcome::magnitude("deflection", "Vertical deflection δ ≤ L/ratio [mm]", "Vertikale Durchbiegung δ ≤ L/Faktor [mm]", LEN, delta, span * 1000.0 / ratio, format!("δ = {} mm, L/{} = {} mm", f(delta), f(ratio), f(span * 1000.0 / ratio))).resting_on(lenient).registry_limit(c, "deflection_ratio", id).rests_on(c, &["deflection"]).positive_bound(c, "deflection_ratio"));
    }
    Ok(out)
}

pub const ANNEX_ENTRIES: &[Entry] = &[
    Entry { id: "E90.22", part: "Annex A1", clause: "Table A1.1", en: "ψ factors for buildings", de: "ψ-Beiwerte Hochbau", inputs: &["category", "altitude"], eval: e90_22 },
    Entry { id: "E90.24", part: "Annex A1", clause: "A1.4", en: "Serviceability of buildings", de: "Gebrauchstauglichkeit Hochbau", inputs: &["span", "cantilever", "w_c", "w1", "w2", "w3", "ratio_net", "ratio_w3", "f1", "f_min", "u", "h_total", "drift_ratio", "u_storey", "h_storey", "storey_ratio"], eval: e90_24 },
    Entry { id: "E90.25", part: "Annex A2", clause: "Tables A2.1-A2.3", en: "ψ factors for bridges", de: "ψ-Beiwerte Brücken", inputs: &["category"], eval: e90_25 },
    Entry { id: "E90.26", part: "Annex A2", clause: "Table A2.4", en: "Partial factors and combinations for bridges", de: "Teilsicherheitsbeiwerte und Kombinationen Brücken", inputs: &["actions", "rc", "r_d", "altitude"], eval: e90_26 },
    Entry { id: "E90.27", part: "Annex A2", clause: "A2.4.3-A2.4.4", en: "Serviceability of bridges", de: "Gebrauchstauglichkeit Brücken", inputs: &["acc_v", "acc_v_limit", "acc_h", "crowd", "acc_h_limit", "deck_acc", "track", "twist", "v_kmh", "deflection", "span", "deflection_ratio"], eval: e90_27 },
];
//#endregion 🔖️AnnexEntries

//#region 🔖️ReliabilityEntries
fn e90_28(c: &Case) -> R {
    c.needs(&["rc", "t_years"])?;
    let (rc, period) = (c.class("rc", 1, 3)?, c.n("t_years")?);
    positive(period, "t_years")?;
    let target = target_reliability_index_for(rc, period).ok_or_else(|| outside("rc", 1.0, 3.0))?;
    let mut out = vec![
        info("beta-target", "Target reliability index β", "Zielwert des Zuverlässigkeitsindex β", target, format!("RC{rc}, T = {} a", f(period))),
        info("p-f", "Failure probability Φ(−β)", "Versagenswahrscheinlichkeit Φ(−β)", phi_cdf(-target), format!("β = {}", f(target))),
    ];
    if let Some(b1) = target_reliability_index_for(rc, 1.0) {
        let p50 = -(50.0 * (-phi_cdf(-b1)).ln_1p()).exp_m1();
        out.push(info("beta-50-from-1", "β(50 a) converted from β(1 a)", "β(50 a) umgerechnet aus β(1 a)", -phi_inv(p50), "p_50 = 1 − (1 − p_1)^50".into()));
    }
    if let Some(beta) = c.opt("beta") {
        out.push(Outcome::minimum("beta", "β ≥ β_target", "β ≥ β_Ziel", DIM, beta, target, format!("β = {} vs {}", f(beta), f(target))).steps_de(format!("β = {} gegenüber {}", f(beta), f(target))).resting_on(interpolated_target_note(period)));
    }
    Ok(out)
}

fn dist(c: &Case, prefix: &str) -> Result<Dist, Refusal> {
    let [kind, mean, sd] = ["dist", "mean", "sd"].map(|part| format!("{prefix}_{part}"));
    let (family, average, spread) = (c.choice(&kind)?, c.n(&mean)?, c.n(&sd)?);
    if matches!(family, "lognormal" | "weibull") {
        positive(average, &mean)?;
    } else if !average.is_finite() {
        return Err(Refusal::not_finite(&mean));
    }
    positive(spread, &sd)?;
    Dist::parse(family, average, spread)
}

fn e90_29_multi(c: &Case, r: Dist, e: Dist) -> R {
    let (e2, beta_t) = (dist(c, "e2")?, c.n("beta_t")?);
    let form = form_multi(&r, &[e, e2]);
    if !form.converged || !form.beta.is_finite() {
        return Err(no_design_point(form.iterations));
    }
    let formula = "Rackwitz-Fiessler normal tail, g = R − E₁ − E₂".to_string();
    let formula_de = "Rackwitz-Fießler-Normalverteilungsausläufer, g = R − E₁ − E₂";
    let mut out = vec![
        info("beta", "FORM reliability index β", "FORM-Zuverlässigkeitsindex β", form.beta, format!("{} iterations", form.iterations)).steps_de(format!("{} Iterationen", form.iterations)),
        info("alpha-r", "α_R", "α_R", form.alpha_r, formula.clone()).steps_de(formula_de),
        info("alpha-e", "α_E1", "α_E1", form.alpha_e[0], formula.clone()).steps_de(formula_de),
        info("alpha-e2", "α_E2", "α_E2", form.alpha_e[1], formula).steps_de(formula_de),
        info("r-d", "Design point R_d", "Bemessungspunkt R_d", form.design_r, "X_d at the FORM design point".into()).steps_de("X_d am FORM-Bemessungspunkt"),
        info("e-d", "Design point E1_d", "Bemessungspunkt E1_d", form.design_e[0], "X_d at the FORM design point".into()).steps_de("X_d am FORM-Bemessungspunkt"),
        info("e2-d", "Design point E2_d", "Bemessungspunkt E2_d", form.design_e[1], "X_d at the FORM design point".into()).steps_de("X_d am FORM-Bemessungspunkt"),
        info("p-f", "Failure probability Φ(−β)", "Versagenswahrscheinlichkeit Φ(−β)", form.failure_probability(), "P_f = Φ(−β)".into()),
        Outcome::minimum("beta-target", "β ≥ β_t", "β ≥ β_t", DIM, form.beta, beta_t, format!("β = {} vs β_t = {}", f(form.beta), f(beta_t))).steps_de(format!("β = {} gegenüber β_t = {}", f(form.beta), f(beta_t))).rests_on(c, &["e_mean", "e2_mean"]).positive_bound(c, "beta_t"),
    ];
    let (lead, other) = if form.alpha_e[0].abs() >= form.alpha_e[1].abs() { (0, 1) } else { (1, 0) };
    let (alpha_r, alpha_lead) = annex_c_alphas(c.annex, [e.sd(), e2.sd()][lead], r.sd());
    let alpha_second = annex_c_secondary_alpha(c.annex, alpha_lead);
    let (means, sds) = ([e.mean(), e2.mean()], [e.sd(), e2.sd()]);
    out.push(info("r-d-fixed", "R_d with fixed α_R (C.7)", "R_d mit festem α_R (C.7)", r.mean() - alpha_r * beta_t * r.sd(), format!("μ_R − α_R β_t σ_R with α_R = {}", f(alpha_r))).steps_de(format!("μ_R − α_R β_t σ_R mit α_R = {}", f(alpha_r))));
    out.push(info("e-lead-fixed", "Leading action E_d with α_E (C.7)", "Leiteinwirkung E_d mit α_E (C.7)", means[lead] - alpha_lead * beta_t * sds[lead], format!("E{} leads, α_E = {}", lead + 1, f(alpha_lead))).steps_de(format!("E{} führt, α_E = {}", lead + 1, f(alpha_lead))));
    out.push(info("e-second-fixed", "Secondary action E_d with 0.4 α_E (C.7)", "Begleiteinwirkung E_d mit 0,4 α_E (C.7)", means[other] - alpha_second * beta_t * sds[other], format!("E{} accompanies, α_E = {}", other + 1, f(alpha_second))).steps_de(format!("E{} begleitet, α_E = {}", other + 1, f(alpha_second))));
    for (key, label, k, design) in [("gamma-r", "γ_R = R_k / R_d", c.opt("r_k"), form.design_r), ("gamma-e", "γ_E1 = E1_d / E1_k", c.opt("e_k"), form.design_e[0]), ("gamma-e2", "γ_E2 = E2_d / E2_k", c.opt("e2_k"), form.design_e[1])] {
        if let Some(k) = k {
            out.push(info(key, label, label, if key == "gamma-r" { k / design } else { design / k }, format!("characteristic value {}", f(k))).steps_de(format!("charakteristischer Wert {}", f(k))));
        }
    }
    Ok(out)
}

fn e90_29(c: &Case) -> R {
    c.needs(&["r_dist", "r_mean", "r_sd", "e_dist", "e_mean", "e_sd", "beta_t"])?;
    let [second] = c.groups([(&["e2_dist", "e2_mean", "e2_sd"], &["e2_k"])])?;
    let (r, e, beta_t) = (dist(c, "r")?, dist(c, "e")?, c.n("beta_t")?);
    if second {
        return e90_29_multi(c, r, e);
    }
    let form = form_r_minus_e(&r, &e);
    if !form.converged || !form.beta.is_finite() {
        return Err(no_design_point(form.iterations));
    }
    let (alpha_r, alpha_e) = annex_c_alphas(c.annex, e.sd(), r.sd());
    let r_fixed = r.mean() - alpha_r * beta_t * r.sd();
    let e_fixed = e.mean() - alpha_e * beta_t * e.sd();
    let mut out = vec![
        info("beta", "FORM reliability index β", "FORM-Zuverlässigkeitsindex β", form.beta, format!("{} iterations, converged", form.iterations)).steps_de(format!("{} Iterationen, konvergiert", form.iterations)),
        info("alpha-r", "α_R", "α_R", form.alpha_r, "Rackwitz-Fiessler normal tail".into()).steps_de("Rackwitz-Fießler-Normalverteilungsausläufer"),
        info("alpha-e", "α_E", "α_E", form.alpha_e, "Rackwitz-Fiessler normal tail".into()).steps_de("Rackwitz-Fießler-Normalverteilungsausläufer"),
        info("r-d", "Design point R_d", "Bemessungspunkt R_d", form.design_r, "X_d at the FORM design point".into()).steps_de("X_d am FORM-Bemessungspunkt"),
        info("e-d", "Design point E_d", "Bemessungspunkt E_d", form.design_e, "X_d at the FORM design point".into()).steps_de("X_d am FORM-Bemessungspunkt"),
        info("p-f", "Failure probability Φ(−β)", "Versagenswahrscheinlichkeit Φ(−β)", form.failure_probability(), "P_f = Φ(−β)".into()),
        info("r-d-fixed", "R_d with fixed α_R (C.7)", "R_d mit festem α_R (C.7)", r_fixed, format!("μ_R − α_R β_t σ_R with α_R = {}", f(alpha_r))).steps_de(format!("μ_R − α_R β_t σ_R mit α_R = {}", f(alpha_r))),
        info("e-d-fixed", "E_d with fixed α_E (C.7)", "E_d mit festem α_E (C.7)", e_fixed, format!("μ_E − α_E β_t σ_E with α_E = {}", f(alpha_e))).steps_de(format!("μ_E − α_E β_t σ_E mit α_E = {}", f(alpha_e))),
        Outcome::minimum("beta-target", "β ≥ β_t", "β ≥ β_t", DIM, form.beta, beta_t, format!("β = {} vs β_t = {}", f(form.beta), f(beta_t))).steps_de(format!("β = {} gegenüber β_t = {}", f(form.beta), f(beta_t))).rests_on(c, &["e_mean"]).positive_bound(c, "beta_t"),
    ];
    if let Some(r_k) = c.opt("r_k") {
        out.push(info("gamma-r", "γ_R = R_k / R_d", "γ_R = R_k / R_d", r_k / form.design_r, format!("R_k = {}", f(r_k))));
    }
    if let Some(e_k) = c.opt("e_k") {
        out.push(info("gamma-e", "γ_E = E_d / E_k", "γ_E = E_d / E_k", form.design_e / e_k, format!("E_k = {}", f(e_k))));
    }
    Ok(out)
}

fn e90_30_standard(c: &Case, pairs: &str) -> R {
    let results = parse_pairs("pairs", "r_e:r_t", pairs)?;
    let (eta_d, gamma_m, v_rt) = (c.n("eta_d")?, c.n("gamma_m")?, c.n("v_rt")?);
    non_negative(v_rt, "v_rt")?;
    positive(gamma_m, "gamma_m")?;
    let g_rt_mean = c.n("g_rt_mean")?;
    positive(g_rt_mean, "g_rt_mean")?;
    let fit = standard_evaluation(c.annex, &results, v_rt, g_rt_mean)?;
    let steps = format!("n = {}, b = Σ r_e r_t / Σ r_t²", results.len());
    Ok(vec![
        info("b", "Mean correction b (D.7.2)", "Mittlerer Korrekturfaktor b (D.7.2)", fit.b, steps),
        info("v-delta", "Error scatter V_δ", "Streuung des Modellfehlers V_δ", fit.v_delta, "V_δ² = exp(s²(ln δ)) − 1".into()),
        info("v-r", "Resistance scatter V_r", "Streuung des Widerstands V_r", fit.v_r, "V_r² = (V_δ² + 1)(V_rt² + 1) − 1".into()),
        info("k-n", "k_n (Table D1, V unknown)", "k_n (Tabelle D1, V unbekannt)", fit.k_n, format!("n = {}", results.len())),
        info("r-k", "Characteristic resistance r_k", "Charakteristischer Widerstand r_k", fit.r_k, format!("b g_rt(X_m) exp(−k_∞ α_rt Q_rt − k_n α_δ Q_δ − Q²/2), k_∞ = {}", f(fit.k_infinity))),
        info("r-d", "Design resistance r_d = η_d r_k / γ_M", "Bemessungswiderstand r_d = η_d r_k / γ_M", eta_d * fit.r_k / gamma_m, format!("{} · {} / {}", f(eta_d), f(fit.r_k), f(gamma_m))),
        info("sample-size", "Number of results behind V_δ", "Anzahl der Versuche für V_δ", results.len() as f64, format!("n = {}", results.len())),
    ])
}

fn e90_30(c: &Case) -> R {
    if ["pairs", "v_rt", "g_rt_mean"].iter().any(|key| c.entered(key)) {
        c.needs(&["pairs", "v_rt", "g_rt_mean", "eta_d", "gamma_m"])?;
        return e90_30_standard(c, c.s("pairs")?);
    }
    c.needs(&["n", "mean", "v", "v_known", "dist", "eta_d", "gamma_m"])?;
    let n = c.n("n")?;
    if n < TESTS_WITH_KNOWN_SCATTER {
        return Err(Refusal::out_of_range("n", TESTS_WITH_KNOWN_SCATTER..));
    }
    let (mean, eta_d, gamma_m) = (c.n("mean")?, c.n("eta_d")?, c.n("gamma_m")?);
    let v_known = c.n("v_known")? > 0.5;
    let v = c.n("v")?;
    non_negative(v, "v")?;
    positive(gamma_m, "gamma_m")?;
    let kn = k_n(c.annex, n, v_known).ok_or_else(|| Refusal::new("value.test-count", &["n"], format!("Without a known coefficient of variation, Table D1 needs at least {TESTS_WITH_UNKNOWN_SCATTER} tests"), format!("Ohne bekannten Variationskoeffizienten braucht Tabelle D1 mindestens {TESTS_WITH_UNKNOWN_SCATTER} Versuche")))?;
    let lognormal = c.choice("dist")? == "lognormal";
    if lognormal {
        positive(mean, "mean")?;
    }
    let x_k = if lognormal {
        let s_y = (1.0 + v * v).ln().sqrt();
        (mean.ln() - 0.5 * s_y * s_y - kn * s_y).exp()
    } else {
        mean * (1.0 - kn * v)
    };
    let x_d = eta_d * x_k / gamma_m;
    let mut out = vec![
        info("k-n", "k_n (Table D1)", "k_n (Tabelle D1)", kn, format!("n = {}, V {}", f(n), if v_known { "known" } else { "unknown" })).steps_de(format!("n = {}, V {}", f(n), if v_known { "bekannt" } else { "unbekannt" })),
        info("x-k", "Characteristic value X_k", "Charakteristischer Wert X_k", x_k, if lognormal { "exp(m_y − k_n s_y)".into() } else { "m_X (1 − k_n V_X)".into() }),
        info("x-d", "Design value X_d = η_d X_k / γ_m", "Bemessungswert X_d = η_d X_k / γ_m", x_d, format!("{} · {} / {}", f(eta_d), f(x_k), f(gamma_m))),
    ];
    if v_known {
        let kd = k_d_n(c.annex, n, true).ok_or_else(|| Refusal::out_of_range("n", TESTS_WITH_KNOWN_SCATTER..))?;
        let x_direct = eta_d * if lognormal {
            let s_y = (1.0 + v * v).ln().sqrt();
            (mean.ln() - 0.5 * s_y * s_y - kd * s_y).exp()
        } else {
            mean * (1.0 - kd * v)
        };
        out.push(info("k-d-n", "k_d,n (Table D2, V known)", "k_d,n (Tabelle D2, V bekannt)", kd, format!("n = {}", f(n))));
        out.push(info("x-d-direct", "Design value X_d = η_d m (1 − k_d,n V)", "Bemessungswert X_d = η_d m (1 − k_d,n V)", x_direct, format!("{} · {} (1 − {} · {})", f(eta_d), f(mean), f(kd), f(v))));
    }
    if n < 3.0 {
        out.push(Outcome::notice("few-tests", "Fewer than 3 tests", "Weniger als 3 Versuche", DIM, 3.0 - n, format!("n = {}: the result rests on the assumed V", f(n))).steps_de(format!("n = {}: Das Ergebnis beruht auf dem angenommenen V", f(n))).without_registry());
    }
    if !v_known {
        out.push(info("sample-size", "Number of samples behind V", "Anzahl der Proben für V", n, format!("n = {}", f(n))));
    }
    Ok(out)
}

pub const RELIABILITY_ENTRIES: &[Entry] = &[
    Entry { id: "E90.28", part: "Annex B", clause: "Table B2", en: "Reliability differentiation", de: "Zuverlässigkeitsdifferenzierung", inputs: &["rc", "t_years", "beta"], eval: e90_28 },
    Entry { id: "E90.29", part: "Annex C", clause: "C.5-C.7", en: "Reliability analysis (FORM)", de: "Zuverlässigkeitsanalyse (FORM)", inputs: &["r_dist", "r_mean", "r_sd", "e_dist", "e_mean", "e_sd", "beta_t", "r_k", "e_k", "e2_dist", "e2_mean", "e2_sd", "e2_k"], eval: e90_29 },
    Entry { id: "E90.30", part: "Annex D", clause: "D7", en: "Design assisted by testing", de: "Versuchsgestützte Bemessung", inputs: &["n", "mean", "v", "v_known", "dist", "eta_d", "gamma_m", "pairs", "v_rt", "g_rt_mean"], eval: e90_30 },
];
//#endregion 🔖️ReliabilityEntries

#[path = "📚️inputs/🦀️.rs"]
pub mod case_inputs;

#[path = "🗂️cases/🦀️.rs"]
mod cases;
pub use cases::*;

#[cfg(test)]
#[path = "🧪️tests/🗣️german-reasons/🦀️.rs"]
mod german_reasons;
