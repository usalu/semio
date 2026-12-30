//! 0️⃣ Stated zeros: a document says of an entry that its 0 is meant, and why. Twins: `🟦️.ts` and `🐍️.py`; the shared cases are `🧫️fixtures/🔣️.json`.
//!
//! An entry of 0 can be a true value or a forgotten one, so a check that rests on it stays open. A statement clears its own entry and no other, and never a failure.
//! A statement belongs to the value it was made for: an edit that changes the value drops it ([`followed`]), and undoing the edit brings both back.

use super::{CheckBuilder, CheckStatus, LocalizedCopy, Remedy, SubjectRef};
use semio_framework_value::DslValue;

//#region 🔖️Statement
/// 0️⃣ One entry whose 0 is meant: its value path with `[id=…]` selectors, and the reason.
#[derive(Clone, Debug, PartialEq, semio_framework_dsl_record_derive::DslRecord, value_derive::ToValue, value_derive::FromValue, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree, semio_framework_value::RetainedClone)]
#[canonical_json(owner = semio_framework_pack_json)]
#[cfg_attr(any(test, feature = "compliance-testing"), derive(serde::Serialize, serde::Deserialize))]
pub struct StatedZero {
    pub path: String,
    pub reason: String,
}

/// 🧭️ An entry of a norm where 0 can be true.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZeroPath {
    /// 🧩️ The path with `[]` for every selector, for example `curves[].points`.
    pub template: &'static str,
    /// 🔢️ The field that holds the 0 when the entry is a list of rows; `None` when the entry is the number itself.
    pub member: Option<&'static str>,
    /// 🎚️ Whether the document uses the entry; a statement on an unused entry has no effect and is no contradiction.
    pub used: bool,
    /// 💬️ What the reason has to name, as English and German text.
    pub hint: (&'static str, &'static str),
}

/// ⚖️ What a 0 rests on.
#[derive(Clone, Debug, PartialEq)]
pub enum ZeroBasis {
    /// 🕳️ Nobody said that the 0 is meant.
    Open,
    /// ✍️ It is stated, but without a reason.
    ReasonMissing,
    /// ✅️ It is stated with this reason.
    Stated(String),
}

/// 🚫️ Why a statement contradicts its document.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StatementFault {
    NotAccepted,
    Repeated,
    Missing,
    NotZero,
}
//#endregion 🔖️Statement

//#region 🔖️Entries
/// 🧩️ `path` with `[]` for every `[id=…]` selector; `None` for a position, because positions shift.
fn template(path: &str) -> Option<String> {
    let mut parts = path.split("[id=");
    parts.next().filter(|head| !head.contains('[')).map(str::to_owned).and_then(|head| {
        parts.try_fold(head, |template, part| {
            let (id, rest) = part.split_once(']')?;
            (!id.is_empty() && !rest.contains('[')).then(|| format!("{template}[]{rest}"))
        })
    })
}

/// 🔎️ The entry at `path`; a selector picks the one row with that id, or the map entry with that key.
fn entry<'a>(root: &'a DslValue, path: &str) -> Option<&'a DslValue> {
    let field = |value: &'a DslValue, names: &str| names.split('.').filter(|name| !name.is_empty()).try_fold(value, |value, name| value.get(name));
    let mut parts = path.split("[id=");
    parts.try_fold(field(root, parts.clone().next()?)?, |value, part| {
        let Some((id, rest)) = part.split_once(']') else { return Some(value) };
        let row = match value {
            DslValue::Array(rows) => {
                let mut held = rows.iter().filter(|row| row.get("id").and_then(DslValue::as_str) == Some(id));
                held.next().filter(|_| held.next().is_none())?
            }
            map => map.get(id)?,
        };
        field(row, rest)
    })
}

/// 🟰️ Whether two entries are equal; 0 and 0.0 are the same number, and an object is equal whatever the order of its fields.
fn same(a: &DslValue, b: &DslValue) -> bool {
    match (a, b) {
        (DslValue::Number(_), DslValue::Number(_)) => a.as_f64() == b.as_f64(),
        (DslValue::Array(a), DslValue::Array(b)) => a.len() == b.len() && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (DslValue::Object(fields), DslValue::Object(others)) => fields.len() == others.len() && fields.iter().all(|(key, a)| b.get(key).is_some_and(|b| same(a, b))),
        _ => a == b,
    }
}

fn is_zero(value: &DslValue, member: Option<&str>) -> bool {
    match (value, member) {
        (DslValue::Array(rows), Some(member)) => rows.iter().any(|row| row.get(member).and_then(DslValue::as_f64) == Some(0.0)),
        (value, None) => value.as_f64() == Some(0.0),
        _ => false,
    }
}

/// 🎯️ The entry a statement has to name for the 0 at `path`, with its rule: the entry itself, or the list when the 0 sits in one of its rows.
pub fn covering<'a>(paths: &'a [ZeroPath], path: &str) -> Option<(String, &'a ZeroPath)> {
    paths.iter().filter(|rule| rule.used).find_map(|rule| {
        let list = match rule.member {
            Some(member) => path.strip_suffix(member)?.strip_suffix("].")?.rsplit_once('[').filter(|(_, index)| !index.is_empty() && index.bytes().all(|byte| byte.is_ascii_digit()))?.0,
            None => path,
        };
        (template(list)? == rule.template).then(|| (list.to_owned(), rule))
    })
}
//#endregion 🔖️Entries

//#region 🔖️Rule
/// 🚫️ The statements that contradict the document, by position: on an entry that cannot be 0, made twice, on an entry that does not exist, or on a value that is not 0.
pub fn statement_faults(statements: &[StatedZero], paths: &[ZeroPath], root: &DslValue) -> Vec<(usize, StatementFault)> {
    let fault = |index: usize, statement: &StatedZero| {
        let template = template(&statement.path);
        let Some(rule) = paths.iter().find(|rule| template.as_deref() == Some(rule.template)) else { return Some(StatementFault::NotAccepted) };
        if statements[..index].iter().any(|earlier| earlier.path == statement.path) {
            return Some(StatementFault::Repeated);
        }
        if !rule.used {
            return None;
        }
        match entry(root, &statement.path) {
            None => Some(StatementFault::Missing),
            Some(value) => (!is_zero(value, rule.member)).then_some(StatementFault::NotZero),
        }
    };
    statements.iter().enumerate().filter_map(|(index, statement)| fault(index, statement).map(|fault| (index, fault))).collect()
}

/// ⚖️ What the 0 at `path` rests on; `root` is read only when a statement names the entry, and a statement that contradicts the document counts for nothing.
pub fn zero_basis<Root: std::borrow::Borrow<DslValue>>(statements: &[StatedZero], paths: &[ZeroPath], path: &str, root: impl FnOnce() -> Root) -> ZeroBasis {
    let Some((named, _)) = covering(paths, path) else { return ZeroBasis::Open };
    let mut held = statements.iter().filter(|statement| statement.path == named);
    let (Some(statement), None) = (held.next(), held.next()) else { return ZeroBasis::Open };
    if !statement_faults(std::slice::from_ref(statement), paths, root().borrow()).is_empty() {
        return ZeroBasis::Open;
    }
    match statement.reason.trim() {
        "" => ZeroBasis::ReasonMissing,
        reason => ZeroBasis::Stated(reason.to_owned()),
    }
}

/// 🚷️ Why the edit that states a 0 is refused: no reason, or a statement the document contradicts.
pub fn statement_refusal(statement: &StatedZero, paths: &[ZeroPath], root: &DslValue) -> Option<LocalizedCopy> {
    if statement.reason.trim().is_empty() {
        return Some(LocalizedCopy::new("A stated 0 needs a reason.", "Eine bestätigte 0 braucht eine Begründung."));
    }
    statement_faults(std::slice::from_ref(statement), paths, root).first().map(|(_, fault)| {
        let (en, de) = fault_words(*fault);
        LocalizedCopy::new(format!("This entry: {en}."), format!("Dieser Eintrag: {de}."))
    })
}

/// ✏️ What an editor writes at [`STATED_ZERO_FIELD`] of an entry.
#[derive(Clone, Debug, PartialEq)]
pub enum StatementEdit {
    State(StatedZero),
    Withdraw(String),
}

/// 🏷️ The field an editor sets below an entry to state its 0: text is the reason, blank text or null withdraws the statement.
pub const STATED_ZERO_FIELD: &str = ".statedZero";

/// 🧭️ The entry whose statement `path` edits, when a 0 can be meant there.
pub fn stated_entry<'a>(paths: &[ZeroPath], path: &'a str) -> Option<&'a str> {
    let entry = path.strip_suffix(STATED_ZERO_FIELD)?;
    let named = template(entry)?;
    paths.iter().any(|rule| rule.template == named).then_some(entry)
}

/// ✏️ The statement edit of `path` and `value`; `None` when `path` is no such field, and the reason when the edit is refused.
pub fn statement_edit(path: &str, value: &DslValue, statements: &[StatedZero], paths: &[ZeroPath], root: &DslValue) -> Option<Result<StatementEdit, LocalizedCopy>> {
    let entry = path.strip_suffix(STATED_ZERO_FIELD)?;
    let reason = value.as_str().unwrap_or_default().trim();
    if reason.is_empty() && statements.iter().any(|statement| statement.path == entry) {
        return Some(Ok(StatementEdit::Withdraw(entry.to_owned())));
    }
    stated_entry(paths, path)?;
    let statement = StatedZero { path: entry.to_owned(), reason: reason.to_owned() };
    Some(statement_refusal(&statement, paths, root).map_or(Ok(StatementEdit::State(statement)), Err))
}

/// 🔗️ The statements that survive an edit: those whose own entry still has the same value. What counts is the value, not the command.
pub fn followed(statements: &[StatedZero], before: &DslValue, after: &DslValue) -> Vec<StatedZero> {
    statements.iter().filter(|statement| match (entry(before, &statement.path), entry(after, &statement.path)) {
        (Some(before), Some(after)) => same(before, after),
        (before, after) => before.is_none() && after.is_none(),
    }).cloned().collect()
}

/// ↪️ The statements an edit of several steps must make again: a step dropped them, but the entry ends with the same value, at its old path or under the `renamed` row.
pub fn restated(statements: &[StatedZero], held: &[StatedZero], before: &DslValue, after: &DslValue, renamed: Option<(&str, &str)>) -> Vec<StatedZero> {
    statements
        .iter()
        .filter_map(|statement| {
            let path = renamed.and_then(|(old, new)| statement.path.strip_prefix(old).map(|rest| format!("{new}{rest}"))).unwrap_or_else(|| statement.path.clone());
            let value = entry(before, &statement.path)?;
            (entry(after, &path).is_some_and(|after| same(after, value)) && !held.iter().any(|kept| kept.path == path)).then(|| StatedZero { path, reason: statement.reason.clone() })
        })
        .collect()
}
//#endregion 🔖️Rule

//#region 🔖️Diff
/// 🔺️ Keyed diff of the stated zeros: rows stated or stated anew, and paths withdrawn. The list stays sorted by path, so undoing an edit restores it exactly.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord)]
#[cfg_attr(any(test, feature = "compliance-testing"), derive(serde::Serialize, serde::Deserialize))]
#[cfg_attr(any(test, feature = "compliance-testing"), serde(default))]
#[value(default)]
pub struct StatedZerosRows {
    pub stated: Vec<StatedZero>,
    pub withdrawn: Vec<String>,
}

impl StatedZerosRows {
    pub fn stating(statement: StatedZero) -> Self {
        Self { stated: vec![statement], withdrawn: Vec::new() }
    }

    pub fn withdrawing(path: impl Into<String>) -> Self {
        Self { stated: Vec::new(), withdrawn: vec![path.into()] }
    }

    /// 🔗️ The withdrawals an edit from `before` to `after` causes.
    pub fn following(statements: &[StatedZero], before: &DslValue, after: &DslValue) -> Self {
        let kept = followed(statements, before, after);
        Self { stated: Vec::new(), withdrawn: statements.iter().filter(|statement| !kept.contains(statement)).map(|statement| statement.path.clone()).collect() }
    }

    pub fn is_empty(&self) -> bool {
        self.stated.is_empty() && self.withdrawn.is_empty()
    }

    pub fn applied(&self, base: &[StatedZero]) -> Vec<StatedZero> {
        let touched = |path: &String| self.withdrawn.contains(path) || self.stated.iter().any(|statement| statement.path == *path);
        let mut rows: Vec<_> = base.iter().filter(|statement| !touched(&statement.path)).chain(&self.stated).cloned().collect();
        rows.sort_by(|a, b| a.path.cmp(&b.path));
        rows
    }

    pub fn absorb(&mut self, later: Self) {
        self.stated.retain(|statement| !later.withdrawn.contains(&statement.path) && !later.stated.iter().any(|other| other.path == statement.path));
        self.withdrawn.retain(|path| !later.withdrawn.contains(path) && !later.stated.iter().any(|other| other.path == *path));
        self.stated.extend(later.stated);
        self.withdrawn.extend(later.withdrawn);
    }

    pub fn inverse(&self, base: &[StatedZero]) -> Self {
        let mut inverse = Self::default();
        for path in self.withdrawn.iter().chain(self.stated.iter().map(|statement| &statement.path)) {
            match base.iter().find(|statement| statement.path == *path) {
                Some(statement) => inverse.stated.push(statement.clone()),
                None => inverse.withdrawn.push(path.clone()),
            }
        }
        inverse
    }
}

/// 🚫️ Why a document with these statements cannot be imported: an empty list, a path stated twice, or rows out of order. One written form per document keeps an undone edit identical to its base.
pub fn statements_refusal(statements: Option<&[StatedZero]>) -> Option<LocalizedCopy> {
    let statements = statements?;
    if statements.is_empty() {
        return Some(LocalizedCopy::new("An empty list of stated zeros is left out.", "Eine leere Liste bestätigter Nullen entfällt."));
    }
    let pair = statements.windows(2).find(|pair| pair[0].path >= pair[1].path)?;
    Some(if statements.iter().filter(|statement| statement.path == pair[0].path).count() > 1 {
        fault_copy(StatementFault::Repeated, &LocalizedCopy::new(format!("`{}`", pair[0].path), format!("`{}`", pair[0].path)))
    } else {
        LocalizedCopy::new(format!("Stated zeros are sorted by path; `{}` comes too late.", pair[1].path), format!("Bestätigte Nullen sind nach Pfad sortiert; `{}` steht zu weit hinten.", pair[1].path))
    })
}
//#endregion 🔖️Diff

//#region 🔖️Copy
/// 🗣️ A contradicting statement in words.
pub fn fault_copy(fault: StatementFault, name: &LocalizedCopy) -> LocalizedCopy {
    let (en, de) = fault_words(fault);
    LocalizedCopy::new(format!("Stated 0 at {}: {en}.", name.en), format!("Bestätigte 0 bei {}: {de}.", name.de))
}

/// 🗣️ Why a statement is contradicted, in English and German.
fn fault_words(fault: StatementFault) -> (&'static str, &'static str) {
    match fault {
        StatementFault::NotAccepted => ("a 0 there is never meant", "eine 0 ist dort nie gemeint"),
        StatementFault::Repeated => ("the 0 is stated twice", "die 0 ist zweimal bestätigt"),
        StatementFault::Missing => ("there is no such entry", "diesen Eintrag gibt es nicht"),
        StatementFault::NotZero => ("the entry is not 0", "der Eintrag ist nicht 0"),
    }
}

/// 0️⃣ Lets a check rest on `entries` that are 0. A stated entry counts and the row quotes its reason; every other one leaves the check open and is named, also where the 0 made it not applicable. A failure stays a failure.
pub fn rests_on_zeros(check: CheckBuilder, entries: Vec<SubjectRef>, statements: &[StatedZero], paths: &[ZeroPath], root: impl Fn() -> DslValue) -> CheckBuilder {
    if entries.is_empty() || check.fails() {
        return check;
    }
    let join = |parts: &[String]| parts.join(", ");
    let tree = std::cell::OnceCell::new();
    let (mut reasons, mut open, mut remedies) = ((Vec::new(), Vec::new()), (Vec::new(), Vec::new()), Vec::new());
    for entry in entries {
        let basis = zero_basis(statements, paths, &entry.path, || tree.get_or_init(&root));
        if let ZeroBasis::Stated(reason) = &basis {
            reasons.0.push(format!("{} (“{reason}”)", entry.label.en));
            reasons.1.push(format!("{} („{reason}“)", entry.label.de));
            continue;
        }
        open.0.push(entry.label.en.clone());
        open.1.push(entry.label.de.clone());
        let hint = covering(paths, &entry.path).map(|(_, rule)| rule.hint);
        let action = match (basis, hint) {
            (ZeroBasis::ReasonMissing, Some((en, de))) => LocalizedCopy::new(format!("The 0 is stated without a reason. Give the reason: {en}."), format!("Die 0 ist ohne Begründung bestätigt. Begründung angeben: {de}.")),
            (_, Some((en, de))) => LocalizedCopy::new(
                format!("Enter the value: {}. If the 0 is meant, state it with a reason: {en}.", entry.label.en),
                format!("Wert eintragen: {}. Ist die 0 gemeint, mit Begründung bestätigen: {de}.", entry.label.de),
            ),
            _ => LocalizedCopy::new(format!("Enter the value: {}.", entry.label.en), format!("Wert eintragen: {}.", entry.label.de)),
        };
        remedies.push(Remedy::advisory(entry, action));
    }
    if open.0.is_empty() {
        let explanation = LocalizedCopy::new(
            format!("{} Stated as meant to be 0: {}.", check.explanation.en, join(&reasons.0)).trim().to_owned(),
            format!("{} Als gemeinte 0 bestätigt: {}.", check.explanation.de, join(&reasons.1)).trim().to_owned(),
        );
        return check.explanation(explanation);
    }
    let mut check = check.evidence_only(CheckStatus::UnverifiedBasis).explanation(LocalizedCopy::new(
        format!("Entered as 0: {}. This can be meant or forgotten, so the check stays open.", join(&open.0)),
        format!("Mit 0 eingetragen: {}. Das kann gemeint oder vergessen sein, der Nachweis bleibt offen.", join(&open.1)),
    ));
    check.not_applicable = false;
    remedies.into_iter().fold(check, CheckBuilder::remedy)
}
//#endregion 🔖️Copy

#[cfg(test)]
#[path = "🧪️tests/🦀️.rs"]
mod tests;
