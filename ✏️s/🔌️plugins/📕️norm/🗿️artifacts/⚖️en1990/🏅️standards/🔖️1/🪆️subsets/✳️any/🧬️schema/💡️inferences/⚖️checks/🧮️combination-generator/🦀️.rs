//! 🧮️ EN 1990 combination generator: Eq. 6.10, 6.10a/b, 6.11b, 6.12b and 6.14b-6.16b with leading and accompanying variable actions and mutually exclusive action groups. See [`super`].

use super::*;
use semio_s_plugin_norm_compliance::Refusal;

//#region 🔖️ActionModel
/// 🏷️ Action classes of EN 1990 4.1.1 that decide the combination role.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ActionClass {
    Permanent,
    Prestress,
    Variable,
    Accidental,
    Seismic,
}

impl ActionClass {
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "G" => Some(Self::Permanent),
            "P" => Some(Self::Prestress),
            "Q" => Some(Self::Variable),
            "A" => Some(Self::Accidental),
            "E" => Some(Self::Seismic),
            _ => None,
        }
    }
}

/// 🏷️ The group an entry names: spaces around it do not count, and nothing or a dash names none, so that such actions act together with every other one.
pub fn group_name(text: &str) -> &str {
    Some(text.trim()).filter(|name| *name != "-").unwrap_or("")
}

/// 🎚️ Project overrides of the annex factors of one action (EN 1990 A1: the National Annex values are replaced only where the annex allows it): γ (γ_G,sup of a permanent action, γ_Q of a variable one) and ψ₀, ψ₁, ψ₂; `None` keeps the annex value.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ActionOverride {
    pub gamma: Option<f64>,
    pub psi: [Option<f64>; 3],
}

impl ActionOverride {
    pub fn is_empty(&self) -> bool {
        self.gamma.is_none() && self.psi.iter().all(Option::is_none)
    }

    fn applied(&self, row: PsiRow) -> PsiRow {
        PsiRow { psi_0: self.psi[0].unwrap_or(row.psi_0), psi_1: self.psi[1].unwrap_or(row.psi_1), psi_2: self.psi[2].unwrap_or(row.psi_2) }
    }
}

/// ⚡️ One action reduced to its effect on the verified point: `value` is the signed characteristic or design effect (the sign decides whether it is adverse or relieving in a direction), `group` a traffic load group, whose components act together and exclude every other one, or for any other action a set of alternatives of which one acts at a time ("" = independent).
#[derive(Clone, Debug, PartialEq)]
pub struct Action {
    pub id: String,
    pub class: ActionClass,
    pub value: f64,
    pub category: String,
    pub group: String,
    pub psi_scale: f64,
    pub cap: Option<f64>,
    pub overrides: ActionOverride,
    pub one_way: bool,
}

impl Action {
    pub fn new(id: impl Into<String>, class: ActionClass, value: f64) -> Self {
        Self { id: id.into(), class, value, category: String::new(), group: String::new(), psi_scale: 1.0, cap: None, overrides: ActionOverride::default(), one_way: false }
    }

    pub fn category(mut self, category: impl Into<String>) -> Self {
        self.category = category.into();
        self
    }

    pub fn group(mut self, group: impl Into<String>) -> Self {
        self.group = group_name(&group.into()).to_owned();
        self
    }

    /// 🧢️ Upper bound of |value| while a traffic load group acts together with this action (F*_W of Annex A2.2.2); `None` = uncapped.
    pub fn cap(mut self, cap: f64) -> Self {
        self.cap = Some(cap);
        self
    }

    /// 🎚️ Project overrides of γ and ψ of this action (see [`ActionOverride`]).
    pub fn overrides(mut self, overrides: ActionOverride) -> Self {
        self.overrides = overrides;
        self
    }

    /// ➡️ Declares that an accidental action acts only in the sense of its sign; without this it acts in both senses.
    pub fn one_way(mut self) -> Self {
        self.one_way = true;
        self
    }

    /// 🏛️ Scale φ of ψ_2 in the seismic combination 6.12b (ψ_E,i = φ·ψ_2,i, EN 1998-1 4.2.4); 1.0 elsewhere.
    pub fn psi_scale(mut self, scale: f64) -> Self {
        self.psi_scale = scale;
        self
    }

    /// 🔤️ Parses `id|class|value|category|group|psi_scale|cap` rows; the last four parts are optional, `-` means empty (scale 1, no cap); the category `one-way` of an accidental action declares that it acts only in the sense of its sign.
    pub fn parse(row: &str) -> Result<Self, Refusal> {
        let form = || Refusal::new("series.action-row", &["actions"], "Row “{value}” of the actions must have the form id|class|value, with the class G, P, Q, A or E and a number as value", "Zeile „{value}“ der Einwirkungen muss die Form id|class|value haben, mit der Klasse G, P, Q, A oder E und einer Zahl als Wert").with_value(row);
        let parts: Vec<&str> = row.split('|').map(str::trim).collect();
        if parts.len() < 3 {
            return Err(form());
        }
        let class = ActionClass::parse(parts[1]).ok_or_else(form)?;
        let number = |text: &str| text.parse::<f64>().ok().filter(|value| value.is_finite());
        let value = number(parts[2]).ok_or_else(form)?;
        let part = |index: usize| parts.get(index).copied().filter(|text| *text != "-").unwrap_or("");
        let bounded = |index: usize, valid: fn(f64) -> bool| match part(index) {
            "" => Ok(None),
            text => number(text).filter(|value| valid(*value)).map(Some).ok_or_else(|| Refusal::new("series.action-bounds", &["actions"], "Row “{value}” of the actions needs a scale φ of ψ₂ above 0 and up to 1 as sixth part and a cap of at least 0 as seventh part", "Zeile „{value}“ der Einwirkungen braucht als sechsten Teil einen Beiwert φ für ψ₂ über 0 bis 1 und als siebten Teil eine Obergrenze von mindestens 0").with_value(row)),
        };
        Ok(Self { id: parts[0].into(), class, value, category: part(3).into(), group: part(4).into(), psi_scale: bounded(5, |scale| scale > 0.0 && scale <= 1.0)?.unwrap_or(1.0), cap: bounded(6, |cap| cap >= 0.0)?, overrides: ActionOverride::default(), one_way: class == ActionClass::Accidental && part(3) == "one-way" })
    }

    /// 🔤️ Parses a `;`-separated list of action rows.
    pub fn parse_list(text: &str) -> Result<Vec<Self>, Refusal> {
        text.split(';').map(str::trim).filter(|row| !row.is_empty()).map(Self::parse).collect()
    }
}
//#endregion 🔖️ActionModel

//#region 🔖️Equations
/// 🔢️ The EN 1990 equations the generator evaluates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Equation {
    E610,
    E610a,
    E610b,
    E611b,
    E612b,
    Characteristic,
    Frequent,
    QuasiPermanent,
}

impl Equation {
    pub fn label(self) -> &'static str {
        match self {
            Self::E610 => "6.10",
            Self::E610a => "6.10a",
            Self::E610b => "6.10b",
            Self::E611b => "6.11b",
            Self::E612b => "6.12b",
            Self::Characteristic => "6.14b",
            Self::Frequent => "6.15b",
            Self::QuasiPermanent => "6.16b",
        }
    }

    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::E610 => ("Fundamental combination", "Grundkombination"),
            Self::E610a => ("Fundamental combination (a)", "Grundkombination (a)"),
            Self::E610b => ("Fundamental combination (b)", "Grundkombination (b)"),
            Self::E611b => ("Accidental combination", "Außergewöhnliche Kombination"),
            Self::E612b => ("Seismic combination", "Erdbebenkombination"),
            Self::Characteristic => ("SLS characteristic combination", "GZG charakteristische Kombination"),
            Self::Frequent => ("SLS frequent combination", "GZG häufige Kombination"),
            Self::QuasiPermanent => ("SLS quasi-permanent combination", "GZG quasi-ständige Kombination"),
        }
    }

    pub fn ultimate(self) -> bool {
        matches!(self, Self::E610 | Self::E610a | Self::E610b)
    }
}

/// 🧭️ Everything the generator needs besides the actions.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Context {
    pub annex: AnnexChoice,
    pub domain: Domain,
    pub set: FactorSet,
    pub k_fi: f64,
    pub accidental_leading_psi1: bool,
    pub transient: bool,
    pub wind_thermal_exclusive: bool,
    pub xi: Option<f64>,
    pub k_fi_overridden: bool,
}

impl Context {
    pub fn new(annex: AnnexChoice, domain: Domain, set: FactorSet, k_fi: f64) -> Self {
        Self { annex, domain, set, k_fi, accidental_leading_psi1: true, transient: false, wind_thermal_exclusive: domain == Domain::Bridge && ndp(annex, "ndp.en1990.a2.wind_thermal.simultaneous") < 0.5, xi: None, k_fi_overridden: false }
    }

    /// 🎚️ Project override of the reduction factor ξ of Eq. 6.10b.
    pub fn with_xi(mut self, xi: f64) -> Self {
        self.xi = Some(xi);
        self
    }

    /// 🎚️ Marks the K_FI of this context as a project override (the value itself is the `k_fi` argument of [`Self::new`]).
    pub fn with_k_fi_override(mut self) -> Self {
        self.k_fi_overridden = true;
        self
    }

    /// 🛠️ The transient (execution) situation: only execution actions act as variable actions, the persistent situation excludes them.
    pub fn transient(mut self) -> Self {
        self.transient = true;
        self
    }
}

/// 🧾️ One contribution to a combination: the action, its total factor and its signed contribution.
#[derive(Clone, Debug, PartialEq)]
pub struct Term {
    pub action: String,
    pub factor: f64,
    pub contribution: f64,
    pub deviates: bool,
}

/// 🧮️ One generated combination: the unfavourable and favourable sums with the leading unit and the exclusive group that was active.
#[derive(Clone, Debug, PartialEq)]
pub struct Combination {
    pub equation: Equation,
    pub direction: f64,
    pub leading: String,
    pub group: String,
    pub excluded: String,
    pub unfavourable: f64,
    pub favourable: f64,
    pub terms: Vec<Term>,
}

impl Combination {
    /// ➕️ The signed design effect in the combination's direction: adverse contributions plus relieving ones (relieving ones carry the opposite sign).
    pub fn total(&self) -> f64 {
        self.unfavourable + self.favourable
    }

    /// ➖️ The net destabilising effect E_d,dst − E_d,stb (EQU, direction +1): identical to [`Self::total`] because stabilising contributions are negative.
    pub fn net(&self) -> f64 {
        self.total()
    }

    /// 🛡️ The stabilising effect E_d,stb as a positive number.
    pub fn stabilising(&self) -> f64 {
        -self.favourable
    }

    /// 🎚️ Whether any factor of this combination is a project override that deviates from the National Annex.
    pub fn deviates(&self) -> bool {
        self.terms.iter().any(|term| term.deviates)
    }

    /// 🗣️ The combination in one line: equation, leading action, traffic group, excluded family and the factor of every action.
    pub fn describe(&self) -> String {
        self.described(["leading", "group", "without"])
    }

    /// 🇩🇪️ [`Self::describe`] in German, the factors with the decimal comma.
    pub fn describe_de(&self) -> String {
        german_steps(&self.described(["führend", "Gruppe", "ohne"]))
    }

    fn described(&self, [leading, group, without]: [&str; 3]) -> String {
        let mut text = format!("{} {leading}={}", self.equation.label(), if self.leading.is_empty() { "-" } else { &self.leading });
        if !self.group.is_empty() {
            text.push_str(&format!(" {group}={}", self.group));
        }
        if !self.excluded.is_empty() {
            text.push_str(&format!(" {without}={}", self.excluded));
        }
        for term in &self.terms {
            text.push_str(&format!(" {}*{:.4}{}", term.action, term.factor, if term.deviates { "!" } else { "" }));
        }
        text
    }
}

/// 🇩🇪️ `steps` with the decimal comma in every calculated number: the catalogue steps and the combinations write exactly four decimals, which no equation, clause or table number has.
pub fn german_steps(steps: &str) -> String {
    let digits = |from: usize, to: usize| (from..to).all(|at| steps.as_bytes().get(at).is_some_and(u8::is_ascii_digit));
    steps.char_indices().map(|(at, c)| if c == '.' && at > 0 && digits(at - 1, at) && digits(at + 1, at + 5) && !digits(at + 5, at + 6) { ',' } else { c }).collect()
}
//#endregion 🔖️Equations

//#region 🔖️Generator
/// 🧩️ Variable actions that act as one: a single action or the components of a traffic load group; `choice` names the alternatives a single action belongs to, "" for none.
#[derive(Clone)]
struct Unit<'a> {
    id: String,
    members: Vec<&'a Action>,
    choice: &'a str,
}

fn variable_psi(ctx: &Context, action: &Action) -> Result<PsiRow, Refusal> {
    psi_lookup(ctx.annex, &action.category).map(|row| action.overrides.applied(row)).ok_or_else(|| {
        let (id, category) = (&action.id, &action.category);
        Refusal::new("value.psi-category", &["actions"], "The ψ tables hold no row for the category of a variable action: {value}", "Die ψ-Tabellen enthalten keine Zeile für die Kategorie einer veränderlichen Einwirkung: {value}").with_value(format!("{id} – {category}"))
    })
}

/// 🚧️ One variable-action scenario: the active traffic group, what the rules of Annex A2.2.2 exclude and the units that can act.
struct Scenario<'a> {
    group: String,
    excluded: String,
    units: Vec<Unit<'a>>,
}

fn family_of<'a>(unit: &Unit<'a>) -> Option<&'static str> {
    unit.members.iter().find_map(|action| non_simultaneous_family(&action.category))
}

/// 🌬️ Wind and thermal actions never act together (Annex A2.2.2, registry `a2.wind_thermal.simultaneous`): a scenario holding both splits into one without thermal and one without wind.
fn split_exclusive<'a>(ctx: &Context, scenario: Scenario<'a>) -> Vec<Scenario<'a>> {
    let has = |family: &str| scenario.units.iter().any(|unit| family_of(unit) == Some(family));
    if !ctx.wind_thermal_exclusive || !has("wind") || !has("thermal") {
        return vec![scenario];
    }
    ["thermal", "wind"]
        .into_iter()
        .map(|excluded| Scenario { group: scenario.group.clone(), excluded: if scenario.excluded.is_empty() { excluded.into() } else { format!("{}+{excluded}", scenario.excluded) }, units: scenario.units.iter().filter(|unit| family_of(unit) != Some(excluded)).cloned().collect() })
        .collect()
}

fn carries_traffic(unit: &Unit<'_>) -> bool {
    unit.members.iter().any(|action| traffic_group(&action.category).is_some())
}

/// 🚦️ One scenario per traffic load group with every other variable action, and one without traffic when an action is capped beside it: the full wind alone can exceed the capped wind with traffic (Annex A2.2.2).
fn scenarios<'a>(ctx: &Context, variables: &[&'a Action]) -> Vec<Scenario<'a>> {
    let groups: std::collections::BTreeSet<&str> = variables.iter().filter(|action| !action.group.is_empty() && traffic_group(&action.category).is_some()).map(|action| action.group.as_str()).collect();
    let others: Vec<Unit<'a>> = variables.iter().filter(|action| !groups.contains(action.group.as_str())).map(|action| Unit { id: action.id.clone(), members: vec![*action], choice: &action.group }).collect();
    let mut out: Vec<Scenario<'a>> = groups
        .iter()
        .map(|group| {
            let components = Unit { id: (*group).into(), members: variables.iter().copied().filter(|action| action.group == *group).collect(), choice: "" };
            Scenario { group: (*group).into(), excluded: String::new(), units: others.iter().cloned().chain([components]).collect() }
        })
        .collect();
    if out.is_empty() {
        out.push(Scenario { group: String::new(), excluded: String::new(), units: others.clone() });
    }
    if variables.iter().any(|action| action.cap.is_some()) && out.iter().any(|scenario| scenario.units.iter().any(carries_traffic)) {
        out.push(Scenario { group: String::new(), excluded: "traffic".into(), units: others.into_iter().filter(|unit| !carries_traffic(unit)).collect() });
    }
    out.into_iter().flat_map(|scenario| split_exclusive(ctx, scenario)).collect()
}

/// 🧢️ The value an action contributes in a scenario: capped at F*_W while a traffic load acts in the same scenario.
fn scenario_value(action: &Action, units: &[Unit<'_>]) -> f64 {
    match action.cap {
        Some(cap) if units.iter().flat_map(|unit| unit.members.iter()).any(|other| traffic_group(&other.category).is_some()) => action.value.signum() * action.value.abs().min(cap),
        _ => action.value,
    }
}

fn push(terms: &mut Vec<Term>, unfavourable: &mut f64, favourable: &mut f64, action: &Action, value: f64, (factor, deviates): (f64, bool), fav_side: bool) {
    let contribution = factor * value;
    terms.push(Term { action: action.id.clone(), factor, contribution, deviates });
    if fav_side {
        *favourable += contribution;
    } else {
        *unfavourable += contribution;
    }
}

/// 🧮️ The maximum-direction combinations of one equation (see [`combinations_dir`]).
pub fn combinations(ctx: &Context, actions: &[Action], equation: Equation) -> Result<Vec<Combination>, Refusal> {
    combinations_dir(ctx, actions, equation, 1.0)
}

/// 🧮️ Generates every combination of one equation in one direction (+1 maximises, −1 minimises the effect): one per (active traffic group, leading variable action); of the alternatives beside the leading action the one with the largest accompanying effect acts, which holds the governing choice because the effects add up; accidental and seismic equations additionally branch per A_d / A_Ed. A permanent action takes γG,sup when its effect adds in the direction and γG,inf when it relieves; a variable action whose effect relieves is never counted; a seismic action and an accidental one that is not declared one-way act in both senses, so their magnitude always adds in the direction.
pub fn combinations_dir(ctx: &Context, actions: &[Action], equation: Equation, direction: f64) -> Result<Vec<Combination>, Refusal> {
    let mut out = Vec::new();
    each_combination(ctx, actions, equation, direction, |combination| out.push(combination))?;
    Ok(out)
}

/// 🌊️ Hands every combination of [`combinations_dir`] to `visit` in generation order and keeps none: their number grows with the variable actions times the design actions and each holds a term per action, so a list of all of them grows with the cube of the document.
pub fn each_combination(ctx: &Context, actions: &[Action], equation: Equation, direction: f64, mut visit: impl FnMut(Combination)) -> Result<(), Refusal> {
    let permanents: Vec<&Action> = actions.iter().filter(|action| action.class == ActionClass::Permanent).collect();
    let prestress: Vec<&Action> = actions.iter().filter(|action| action.class == ActionClass::Prestress).collect();
    let variables: Vec<&Action> = actions.iter().filter(|action| action.class == ActionClass::Variable && action.value * direction > 0.0 && is_execution_category(&action.category) == ctx.transient).collect();
    let design: Vec<&Action> = match equation {
        Equation::E611b => actions.iter().filter(|action| action.class == ActionClass::Accidental).collect(),
        Equation::E612b => actions.iter().filter(|action| action.class == ActionClass::Seismic).collect(),
        _ => Vec::new(),
    };
    if matches!(equation, Equation::E611b | Equation::E612b) && design.is_empty() {
        return Ok(());
    }
    for variable in &variables {
        variable_psi(ctx, variable)?;
    }
    let (g_sup, g_inf) = gamma_g(ctx.annex, ctx.domain, ctx.set);
    let ultimate = equation.ultimate();
    let permanent_factor = |action: &Action, relieving: bool| match (ultimate, relieving) {
        (true, false) => {
            let reduces = equation == Equation::E610b;
            let xi_value = if reduces { ctx.xi.unwrap_or_else(|| xi(ctx.annex, ctx.domain)) } else { 1.0 };
            (ctx.k_fi * action.overrides.gamma.unwrap_or(g_sup) * xi_value, action.overrides.gamma.is_some() || ctx.k_fi_overridden || (reduces && ctx.xi.is_some()))
        }
        (true, true) => (g_inf, false),
        _ => (1.0, false),
    };
    let weigh = |action: &Action, is_lead: bool, value: f64| -> Result<Term, Refusal> {
        let row = variable_psi(ctx, action)?;
        let (ovr, uses_gamma) = (&action.overrides, equation.ultimate());
        let gq = ctx.k_fi * ovr.gamma.unwrap_or_else(|| gamma_q(ctx.annex, ctx.domain, ctx.set, &action.category));
        let psi_slot = match (equation, is_lead) {
            (Equation::E610 | Equation::E610b, true) | (Equation::Characteristic, true) => None,
            (Equation::E610 | Equation::E610a | Equation::E610b, _) | (Equation::Characteristic, false) => Some(0),
            (Equation::E611b, true) => Some(if ctx.accidental_leading_psi1 { 1 } else { 2 }),
            (Equation::Frequent, true) => Some(1),
            _ => Some(2),
        };
        let psi = psi_slot.map_or(1.0, |slot| [row.psi_0, row.psi_1, row.psi_2][slot]) * if equation == Equation::E612b { action.psi_scale } else { 1.0 };
        let factor = if uses_gamma { gq * psi } else { psi };
        let deviates = (uses_gamma && (ovr.gamma.is_some() || ctx.k_fi_overridden)) || psi_slot.is_some_and(|slot| ovr.psi[slot].is_some());
        Ok(Term { action: action.id.clone(), factor, contribution: factor * value, deviates })
    };
    let variable_scenarios = scenarios(ctx, &variables);
    let branches: Vec<Option<&Action>> = if design.is_empty() { vec![None] } else { design.iter().copied().map(Some).collect() };
    for branch in branches {
        for Scenario { group, excluded, units } in &variable_scenarios {
            let leads: Vec<Option<&Unit<'_>>> = if units.is_empty() || equation == Equation::QuasiPermanent || equation == Equation::E612b { vec![None] } else { units.iter().map(Some).collect() };
            let accompanying = units.iter().map(|unit| if unit.choice.is_empty() { Ok(0.0) } else { weigh(unit.members[0], false, scenario_value(unit.members[0], units)).map(|term| term.contribution * direction) }).collect::<Result<Vec<f64>, Refusal>>()?;
            let strongest: Vec<bool> = (0..units.len()).map(|at| units[at].choice.is_empty() || !(0..units.len()).any(|other| units[other].choice == units[at].choice && (accompanying[other] > accompanying[at] || other < at && accompanying[other] == accompanying[at]))).collect();
            for lead in leads {
                let (mut unfavourable, mut favourable, mut terms) = (0.0, 0.0, Vec::new());
                for action in &permanents {
                    let relieving = action.value * direction < 0.0;
                    push(&mut terms, &mut unfavourable, &mut favourable, action, action.value, permanent_factor(action, relieving), relieving && ultimate);
                }
                for action in &prestress {
                    let relieving = action.value * direction < 0.0;
                    push(&mut terms, &mut unfavourable, &mut favourable, action, action.value, (if ultimate { gamma_p(ctx.annex, relieving) } else { 1.0 }, false), relieving && ultimate);
                }
                if let Some(design_action) = branch {
                    let value = if design_action.one_way { design_action.value } else { direction * design_action.value.abs() };
                    push(&mut terms, &mut unfavourable, &mut favourable, design_action, value, (1.0, false), false);
                }
                for (unit, strongest) in units.iter().zip(&strongest) {
                    let is_lead = lead.is_some_and(|candidate| candidate.id == unit.id);
                    let displaced = lead.is_some_and(|candidate| !unit.choice.is_empty() && candidate.choice == unit.choice);
                    if !is_lead && (displaced || !strongest) {
                        continue;
                    }
                    for action in &unit.members {
                        let term = weigh(action, is_lead, scenario_value(action, units))?;
                        unfavourable += term.contribution;
                        terms.push(term);
                    }
                }
                let leading = lead.map(|unit| unit.id.clone()).unwrap_or_default();
                let leading = match (branch, leading.is_empty()) {
                    (Some(design_action), true) => design_action.id.clone(),
                    (Some(design_action), false) => format!("{}+{}", design_action.id, leading),
                    (None, _) => leading,
                };
                visit(Combination { equation, direction, leading, group: group.clone(), excluded: excluded.clone(), unfavourable, favourable, terms });
            }
        }
    }
    Ok(())
}

/// 🎯️ The governing combination of one direction and the number of generated ones, with at most two combinations in memory: the largest total for +1 (the last of equals, like [`governing`]), the smallest for −1 (the first of equals, like [`governing_min`]).
pub fn governing_dir(ctx: &Context, actions: &[Action], equation: Equation, direction: f64) -> Result<(Option<Combination>, usize), Refusal> {
    let (mut best, mut count) = (None::<Combination>, 0);
    each_combination(ctx, actions, equation, direction, |combination| {
        count += 1;
        let governs = best.as_ref().is_none_or(|best| { let order = combination.total().total_cmp(&best.total()); if direction > 0.0 { order.is_ge() } else { order.is_lt() } });
        if governs {
            best = Some(combination);
        }
    })?;
    Ok((best, count))
}

/// 🙃️ The equilibrium combination that lifts what the permanent actions hold down (Table A1.2(A)): `None` while the lasting actions themselves act against the main direction, because then that direction is the stabilising one, or while no combination reverses the effect.
pub fn reversed_equilibrium(ctx: &Context, actions: &[Action]) -> Result<Option<Combination>, Refusal> {
    let lasting: f64 = actions.iter().filter(|action| matches!(action.class, ActionClass::Permanent | ActionClass::Prestress)).map(|action| action.value).sum();
    if lasting < 0.0 {
        return Ok(None);
    }
    Ok(governing_dir(ctx, actions, Equation::E610, -1.0)?.0.filter(|combination| combination.total() < 0.0))
}

/// 📈️ The governing combination of a list: the largest total effect (net destabilising effect for EQU).
pub fn governing(combinations: &[Combination], net: bool) -> Option<&Combination> {
    let key = |combination: &Combination| if net { combination.net() } else { combination.total() };
    combinations.iter().max_by(|left, right| key(left).total_cmp(&key(right)))
}

/// 📉️ The minimum-direction governing combination: the most negative total.
pub fn governing_min(combinations: &[Combination]) -> Option<&Combination> {
    combinations.iter().min_by(|left, right| left.total().total_cmp(&right.total()))
}

/// 🔢️ Whether Eq. 6.10a/b may replace Eq. 6.10: the governing value of the pair is the larger of both.
pub fn governing_610ab(a: &[Combination], b: &[Combination]) -> Option<f64> {
    let left = governing(a, false).map(Combination::total)?;
    let right = governing(b, false).map(Combination::total)?;
    Some(left.max(right))
}
//#endregion 🔖️Generator
