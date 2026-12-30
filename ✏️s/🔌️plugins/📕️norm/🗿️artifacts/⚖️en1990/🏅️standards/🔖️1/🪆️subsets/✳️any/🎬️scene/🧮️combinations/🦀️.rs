//! 🧮️ Combinations: the generated EN 1990 combinations of the whole structure as matrix columns (family, equation, leading action, γ·ψ per action), the active column and the link from a check to its column.
//!
//! The factors do not depend on the member influences, so the columns are generated once from the unit-influence action list of the document; the generator is the one the compliance report uses.

extern crate semio_s_artifact_norm_en1990_checks as checks;
extern crate semio_s_artifact_norm_en1990_inferences as inferences;
extern crate semio_s_artifact_norm_en1990_model as model;
extern crate semio_s_plugin_norm_compliance as norm;

use checks::{each_combination, offers_610ab, Action, ActionClass, Combination, Context, Equation, FactorSet};
use inferences::{actions_with, context_for, member_actions};
use model::En1990Snapshot;
use norm::CheckResult;
use std::{cell::RefCell, rc::Rc};

/// 🏷️ The limit-state family of a matrix column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Str,
    Equ,
    Acc,
    Sei,
    SlsChar,
    SlsFreq,
    SlsQp,
}

impl Family {
    pub const ALL: [Self; 7] = [Self::Str, Self::Equ, Self::Acc, Self::Sei, Self::SlsChar, Self::SlsFreq, Self::SlsQp];

    pub fn key(self) -> &'static str {
        match self {
            Self::Str => "str",
            Self::Equ => "equ",
            Self::Acc => "acc",
            Self::Sei => "sei",
            Self::SlsChar => "sls-char",
            Self::SlsFreq => "sls-freq",
            Self::SlsQp => "sls-qp",
        }
    }

    pub fn title(self) -> (&'static str, &'static str) {
        match self {
            Self::Str => ("STR/GEO", "STR/GEO"),
            Self::Equ => ("EQU", "EQU"),
            Self::Acc => ("Accidental", "Außergewöhnlich"),
            Self::Sei => ("Seismic", "Erdbeben"),
            Self::SlsChar => ("SLS characteristic", "GZG charakteristisch"),
            Self::SlsFreq => ("SLS frequent", "GZG häufig"),
            Self::SlsQp => ("SLS quasi-permanent", "GZG quasi-ständig"),
        }
    }

    fn set(self) -> FactorSet {
        if self == Self::Equ { FactorSet::EquA } else { FactorSet::StrB }
    }

    fn equations(self, offers_ab: bool) -> Vec<Equation> {
        match self {
            Self::Str if offers_ab => vec![Equation::E610a, Equation::E610b],
            Self::Str | Self::Equ => vec![Equation::E610],
            Self::Acc => vec![Equation::E611b],
            Self::Sei => vec![Equation::E612b],
            Self::SlsChar => vec![Equation::Characteristic],
            Self::SlsFreq => vec![Equation::Frequent],
            Self::SlsQp => vec![Equation::QuasiPermanent],
        }
    }

    /// 🔗️ The family a check id belongs to; fatigue is verified on the frequent combination.
    pub fn of_check(id: &str) -> Option<Self> {
        let rest = id.strip_prefix("en1990.")?;
        if rest.starts_with("str.") || rest.starts_with("geo.") {
            Some(Self::Str)
        } else if rest.starts_with("equ.") {
            Some(Self::Equ)
        } else if rest.starts_with("6.11b.") {
            Some(Self::Acc)
        } else if rest.starts_with("6.12b.") {
            Some(Self::Sei)
        } else if rest.starts_with("sls.") {
            [(Equation::Characteristic, Self::SlsChar), (Equation::Frequent, Self::SlsFreq), (Equation::QuasiPermanent, Self::SlsQp)].into_iter().find(|(eq, _)| id.trim_end_matches(".min").ends_with(eq.label())).map(|(_, family)| family)
        } else if rest.starts_with("fat.") {
            Some(Self::SlsFreq)
        } else {
            None
        }
    }
}

/// 🧾️ One matrix column: a generated combination with its stable id `family:equation:leading`.
#[derive(Clone, Debug, PartialEq)]
pub struct Column {
    pub id: String,
    pub family: Family,
    pub combination: Combination,
}

impl Column {
    /// 🔢️ The total factor γ·ψ (with K_FI) an action carries in this column.
    pub fn factor(&self, action: &str) -> Option<f64> {
        let factors: Vec<f64> = self.combination.terms.iter().filter(|t| t.action == action).map(|t| t.factor).collect();
        (!factors.is_empty()).then(|| factors.iter().sum())
    }

    /// 🎚️ Whether a project factor override acts on this action in this column (the factor deviates from the National Annex).
    pub fn deviates(&self, action: &str) -> bool {
        self.combination.terms.iter().any(|t| t.action == action && t.deviates)
    }

    pub fn leading(&self) -> &str {
        if self.combination.leading.is_empty() { "-" } else { &self.combination.leading }
    }

    pub fn is_leading(&self, action: &str) -> bool {
        self.combination.leading.split('+').any(|lead| lead == action)
    }

    pub fn equation(&self) -> Equation {
        self.combination.equation
    }
}

/// ⚡️ The actions of the whole structure with unit influence: the value of an action is its characteristic or design magnitude, negative for a permanent action entered as favourable, which relieves and takes γ_G,inf.
pub fn structure_actions(document: &En1990Snapshot) -> Vec<Action> {
    actions_with(document, |id| if document.permanents.iter().any(|action| action.id == id && action.kind == semio_s_artifact_norm_en1990_model::PermanentKind::GInf) { -1.0 } else { 1.0 })
}

/// 🔢️ The factor of `action` in every column as it acts on `member_id`: a permanent action takes the factor of the member's own combination, every other action that of the column.
pub fn factors_on_member(document: &En1990Snapshot, member_id: &str, action: &str, columns: &[Column]) -> Vec<Option<f64>> {
    let own = permanent_factors(document, member_id, columns).into_iter().find(|(id, _)| id == action);
    own.map_or_else(|| columns.iter().map(|column| column.factor(action)).collect(), |(_, factors)| factors.into_iter().map(Some).collect())
}

/// ✂️ The largest number of columns one equation of a family keeps: every combination up to that number, beyond it the ones with the largest total effect.
pub const COLUMNS_PER_EQUATION: usize = 32;

/// 🧮️ The columns of one document and the number of combinations they were chosen from.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Generated {
    pub columns: Vec<Column>,
    pub total: usize,
}

impl Generated {
    /// 🗣️ Which part of the combinations is shown, in English and German, `None` while all are.
    pub fn note(&self) -> Option<(String, String)> {
        let (shown, total) = (self.columns.len(), self.total);
        (shown < total).then(|| (format!("{shown} of {total} combinations shown, the largest of each equation"), format!("{shown} von {total} Kombinationen gezeigt, je Gleichung die größten")))
    }
}

type Inputs = (Vec<Action>, Vec<Option<Context>>);

thread_local! {
    static LATEST: RefCell<Option<(Inputs, Rc<Generated>)>> = const { RefCell::new(None) };
}

/// ♻️ The columns of the document, generated once per set of actions and factors: the parts of a scene ask for them one after the other.
pub fn generated(document: &En1990Snapshot) -> Rc<Generated> {
    let inputs: Inputs = (structure_actions(document), Family::ALL.into_iter().map(|family| context_for(document, family.set())).collect());
    LATEST.with_borrow_mut(|latest| match latest {
        Some((known, generated)) if *known == inputs => generated.clone(),
        _ => {
            let generated = Rc::new(generate(&inputs));
            *latest = Some((inputs, generated.clone()));
            generated
        }
    })
}

/// 🏁️ The combinations of one equation with the largest totals in generation order, and the number of all.
fn largest(ctx: &Context, actions: &[Action], equation: Equation) -> (Vec<Combination>, usize) {
    let (mut kept, mut total) = (Vec::new(), 0);
    let visited = each_combination(ctx, actions, equation, 1.0, |combination| {
        total += 1;
        kept.push(combination);
        if kept.len() > COLUMNS_PER_EQUATION {
            let least = (0..kept.len()).rev().min_by(|a, b| kept[*a].total().total_cmp(&kept[*b].total())).unwrap_or(0);
            kept.remove(least);
        }
    });
    if visited.is_ok() { (kept, total) } else { Default::default() }
}

fn generate((actions, contexts): &Inputs) -> Generated {
    let mut out = Generated::default();
    for (family, ctx) in Family::ALL.into_iter().zip(contexts) {
        let Some(ctx) = ctx else { continue };
        for equation in family.equations(offers_610ab(ctx.annex, ctx.domain)) {
            let (kept, total) = largest(ctx, actions, equation);
            out.total += total;
            for combination in kept {
                let lead = if combination.leading.is_empty() { "-".to_string() } else { combination.leading.clone() };
                let group = if combination.group.is_empty() { String::new() } else { format!("@{}", combination.group) };
                let mut id = format!("{}:{}:{lead}{group}", family.key(), equation.label());
                let mut n = 1;
                while out.columns.iter().any(|c| c.id == id) {
                    n += 1;
                    id = format!("{}:{}:{lead}{group}#{n}", family.key(), equation.label());
                }
                out.columns.push(Column { id, family, combination });
            }
        }
    }
    out
}

/// 🧮️ The generated combinations of the structure, family by family, in generation order, at most [`COLUMNS_PER_EQUATION`] per equation; empty when the document vocabulary is invalid.
pub fn columns(document: &En1990Snapshot) -> Vec<Column> {
    generated(document).columns.clone()
}

/// 🎯️ The requested column, else the governing STR/GEO column (largest total effect), else the first column.
pub fn active<'a>(columns: &'a [Column], requested: Option<&str>) -> Option<&'a Column> {
    requested
        .and_then(|id| columns.iter().find(|c| c.id == id))
        .or_else(|| columns.iter().filter(|c| c.family == Family::Str).max_by(|a, b| a.combination.total().total_cmp(&b.combination.total())))
        .or_else(|| columns.first())
}

/// 🔗️ The column a check was evaluated on: family from the check id, equation and leading action from the generator description in the explanation; `None` when its combination is one of those left out by [`COLUMNS_PER_EQUATION`].
pub fn column_for_check<'a>(columns: &'a [Column], check: &CheckResult) -> Option<&'a Column> {
    let family = Family::of_check(&check.id)?;
    let text = &check.explanation.en;
    let parsed = text.find("leading=").and_then(|at| {
        let lead: String = text[at + "leading=".len()..].chars().take_while(|c| !c.is_whitespace() && *c != ')').collect();
        let label = text[..at].rsplit(|c: char| c == ' ' || c == '(').find(|part| !part.is_empty()).map(str::to_string)?;
        Some((label, lead))
    });
    let in_family = || columns.iter().filter(|c| c.family == family);
    let Some((label, lead)) = parsed else { return in_family().next() };
    let of_equation = || in_family().filter(|c| c.equation().label() == label);
    of_equation().find(|c| c.leading() == lead).or_else(|| if of_equation().count() < COLUMNS_PER_EQUATION { in_family().next() } else { None })
}

/// 🔗️ The id of the column a check was evaluated on, for the editor: selecting a check selects its combination.
pub fn id_for_check(document: &En1990Snapshot, check: &CheckResult) -> Option<String> {
    column_for_check(&generated(document).columns, check).map(|c| c.id.clone())
}

/// 🔤️ The ids of all columns, the selectable combinations of the editor.
pub fn ids(document: &En1990Snapshot) -> Vec<String> {
    columns(document).into_iter().map(|c| c.id).collect()
}

/// 🪜️ The permanent factor γ_G of every permanent action of a member in every column (EN 1990 A1.3.1: each permanent action takes γ_G,sup where its effect on the member adds in the direction of the combination and γ_G,inf where it relieves): one row per permanent action with an effect on the member, in table order, one value per column. A column the member's own generation does not contain falls back to the factor of the unit-influence column.
pub fn permanent_factors(document: &En1990Snapshot, member_id: &str, columns: &[Column]) -> Vec<(String, Vec<f64>)> {
    let actions = member_actions(document, member_id);
    let permanents: Vec<&Action> = actions.iter().filter(|a| a.class == ActionClass::Permanent && a.value.abs() > 1e-12).collect();
    if permanents.is_empty() {
        return Vec::new();
    }
    let mut per_column: Vec<Option<Vec<f64>>> = vec![None; columns.len()];
    for (at, column) in columns.iter().enumerate() {
        if columns[..at].iter().any(|c| (c.family, c.equation()) == (column.family, column.equation())) {
            continue;
        }
        let Some(ctx) = context_for(document, column.family.set()) else { continue };
        let of_equation: Vec<usize> = (at..columns.len()).filter(|i| (columns[*i].family, columns[*i].equation()) == (column.family, column.equation())).collect();
        let visited = each_combination(&ctx, &actions, column.equation(), 1.0, |own| {
            for &i in of_equation.iter().filter(|i| columns[**i].combination.leading == own.leading && columns[**i].combination.group == own.group) {
                per_column[i].get_or_insert_with(|| permanents.iter().map(|a| own.terms.iter().filter(|t| t.action == a.id).map(|t| t.factor).sum::<f64>()).collect());
            }
        });
        if visited.is_err() {
            of_equation.iter().for_each(|i| per_column[*i] = None);
        }
    }
    let per_column: Vec<Vec<f64>> = per_column.into_iter().zip(columns).map(|(own, column)| own.unwrap_or_else(|| permanents.iter().map(|a| column.factor(&a.id).unwrap_or(0.0)).collect())).collect();
    permanents.iter().enumerate().map(|(i, a)| (a.id.clone(), per_column.iter().map(|values| values[i]).collect())).collect()
}
