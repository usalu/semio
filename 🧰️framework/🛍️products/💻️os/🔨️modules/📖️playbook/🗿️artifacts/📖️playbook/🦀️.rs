//! 🧩️ Playbook document domain + typed VCS on `vcs`.
//!
//! A strict, ordered list of steps containing typed blocks — a Blockly-like
//! visual editor for generating code/data that is list-based, not canvas-based.
//! Block `kind`s beyond [`PLAYBOOK_BUILTIN_KINDS`] are module-contributed
//! (see the `"playbook.blockKind"` topic contribution in `semio-framework-manifest`).

extern crate semio_os_kernel as dsl;
extern crate semio_os_kernel as store;
use semio_os_kernel::os_store;

use semio_framework_value::{DslValue, FromValue, ToValue};
use serde::{Deserialize, Serialize};

pub const PLAYBOOK_DOCUMENT_SCHEMA: &str = "playbook.program";

//#region 🧬️SharedGenerationRoot
#[path = "🧬️generation/🦀️.rs"]
pub mod generation;
pub use generation::{GenerationPlayRoot, GenerationRootRetirement};
//#endregion 🧬️SharedGenerationRoot

pub use builder_kit::{build_palette, build_playbook_list_scene, playbook_builder_action, render_playbook_builder, PlaybookBuilderConfig, PlaybookBuilderLabels, PLAYBOOK_BUILDER_LABELS_EN};
/// 🧬️ Flattens `generation_forms`/`builder_kit` onto the crate root so callers keep the flat
/// `playbook::*` import surface (mirrors how `semio-plugin` flattened these before the move).
pub use generation_forms::{
    add_generation, apply_generation_mutation, generation_operations, handle_generation_action, initial_generation_values, invert_generation_operation, remove_generation, rename_generation, render_generations_tree, select_generation, selected_generation, selected_generation_mut, update_generation_values, generation_field_index, FormGeneration, GenerationMutation, GenerationPlayState,
};

//#region 🔖️Domain
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookStep {
    pub id: String,
    pub title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    pub blocks: Vec<PlaybookBlock>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(statements, block)]
    pub condition: Option<PlaybookExpr>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookBlock {
    pub id: String,
    pub label: String,
    pub kind: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub required: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub placeholder: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub default: Option<DslValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub step: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub unit: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub text: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub options: Option<Vec<PlaybookBlockOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub fields: Option<Vec<PlaybookVectorField>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub schema: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub accept: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub example_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<DslValue>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(statements, block)]
    pub condition: Option<PlaybookExpr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub rules: Option<PlaybookBlockRules>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub appearance: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub allow_other: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub rows: Option<Vec<PlaybookBlockOption>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub alt: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    #[dsl(statements, block)]
    pub expression: Option<PlaybookExpr>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub score: Option<PlaybookBlockScore>,
}

/// 💯️ What one question is worth and the answer that earns it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookBlockScore {
    pub points: u32,
    pub correct: DslValue,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookVectorField {
    pub key: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub value: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookBlockOption {
    pub value: String,
    pub label: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub src: Option<String>,
}

/// 📏️ Optional answer bounds of one question. Lengths count Unicode scalar values; `earliest`/`latest` are ISO text of the
/// question's own kind; `message` replaces the built-in text of every error except `required`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookBlockRules {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min_length: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_length: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub pattern: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub min_selected: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub max_selected: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub earliest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub latest: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

/// 🧮️ Recursive boolean/comparison expression tree, self-referential via `Box` (`Eq`/`Truthy`) and
/// `Vec` (`And`/`Or`) — the dsl:: engine's lazy `fn() -> RecordSpec` internals handle both forms of
/// recursion natively, so this derives like any other `DslEnum`. `Box<PlaybookExpr>` has no direct
/// `DslField` impl (only named `DslRecord`/`DslScalar`/`DslEnum` types do), so every `Box`/`Vec<Self>`
/// field routes through `#[dsl(statements, block)]` (tagged-variant dispatch, wrapped in its own
/// `{ }` so `Eq`'s two boxed fields don't collide as two bare "the record's one Statements field").
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(tag = "kind", rename_all = "camelCase")]
#[value(tag = "kind", rename_all = "camelCase", retire_with = "retire_playbook_expr")]
#[dsl(retire_with = "retire_playbook_expr")]
pub enum PlaybookExpr {
    Const {
        value: DslValue,
    },
    Var {
        name: String,
    },
    Eq {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    And {
        #[dsl(statements, block)]
        items: Vec<PlaybookExpr>,
    },
    Or {
        #[dsl(statements, block)]
        items: Vec<PlaybookExpr>,
    },
    Truthy {
        #[dsl(statements, block)]
        expr: Box<PlaybookExpr>,
    },
    Not {
        #[dsl(statements, block)]
        expr: Box<PlaybookExpr>,
    },
    Greater {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Less {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Contains {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Add {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Subtract {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Multiply {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Divide {
        #[dsl(statements, block)]
        left: Box<PlaybookExpr>,
        #[dsl(statements, block)]
        right: Box<PlaybookExpr>,
    },
    Concat {
        #[dsl(statements, block)]
        items: Vec<PlaybookExpr>,
    },
}

/// ♻️ Retires detached expression trees and intrinsic constants without recursive drops.
pub fn retire_playbook_expr(value: PlaybookExpr) {
    let mut pending = vec![value];
    while let Some(value) = pending.pop() {
        match value {
            PlaybookExpr::Const { value } => <DslValue as FromValue>::retire_decoded(value),
            PlaybookExpr::Var { .. } => {},
            PlaybookExpr::Eq { left, right } | PlaybookExpr::Greater { left, right } | PlaybookExpr::Less { left, right } | PlaybookExpr::Contains { left, right } | PlaybookExpr::Add { left, right } | PlaybookExpr::Subtract { left, right } | PlaybookExpr::Multiply { left, right } | PlaybookExpr::Divide { left, right } => { pending.push(*left); pending.push(*right); },
            PlaybookExpr::And { items } | PlaybookExpr::Or { items } | PlaybookExpr::Concat { items } => pending.extend(items),
            PlaybookExpr::Truthy { expr } | PlaybookExpr::Not { expr } => pending.push(*expr),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
pub struct PlaybookValidationError {
    pub block_id: String,
    pub message: String,
}

pub const PLAYBOOK_BUILTIN_KINDS: &[&str] = &["text", "longText", "number", "slider", "boolean", "single", "multi", "date", "color", "vector", "note", "image", "file", "email", "url", "phone", "time", "dateTime", "rating", "scale", "ranking", "matrix", "signature", "calculated"];

pub fn is_extension_block_kind(kind: &str) -> bool {
    !PLAYBOOK_BUILTIN_KINDS.contains(&kind)
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_os_kernel::DslArtifact, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[serde(rename_all = "camelCase")]
#[value(rename_all = "camelCase")]
#[artifact(id = "playbook.playbook")]
#[dsl(layout = "lines")]
pub struct PlaybookSpec {
    pub schema: String,
    pub id: String,
    pub version: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    #[value(skip_serializing_if = "Option::is_none")]
    pub title: Option<String>,
    pub steps: Vec<PlaybookStep>,
}

pub fn empty_playbook_snapshot() -> PlaybookSpec {
    PlaybookSpec { schema: PLAYBOOK_DOCUMENT_SCHEMA.into(), id: "playbook".into(), version: "1".into(), title: None, steps: vec![PlaybookStep { id: "s".into(), title: "Steps".into(), description: None, blocks: Vec::new(), condition: None }] }
}
//#endregion 🔖️Domain

//#region 🔖️Runtime
pub fn flatten_playbook_blocks(spec: &PlaybookSpec) -> Vec<&PlaybookBlock> {
    spec.steps.iter().flat_map(|step| step.blocks.iter()).collect()
}

pub fn find_block_location<'a>(spec: &'a PlaybookSpec, block_id: &str) -> Option<(&'a PlaybookStep, usize, &'a PlaybookBlock)> {
    for step in &spec.steps {
        if let Some(index) = step.blocks.iter().position(|block| block.id == block_id) {
            return Some((step, index, &step.blocks[index]));
        }
    }
    None
}

pub type PlaybookValues = semio_framework_value_ordered::ordered::OrderedMap<DslValue>;

fn retire_displaced_playbook_value(value: Option<DslValue>) {
    if let Some(value) = value { FromValue::retire_decoded(value); }
}

fn dsl_object_nonempty(value: &DslValue) -> bool {
    matches!(value, DslValue::Object(entries) if !entries.is_empty())
}

pub fn eval_playbook_expr(expr: &PlaybookExpr, values: &PlaybookValues) -> DslValue {
    match expr {
        PlaybookExpr::Const { value } => value.clone(),
        PlaybookExpr::Var { name } => values.get(name).cloned().unwrap_or(DslValue::Null),
        PlaybookExpr::Eq { left, right } => DslValue::Bool(eval_playbook_expr(left, values) == eval_playbook_expr(right, values)),
        PlaybookExpr::And { items } => DslValue::Bool(items.iter().all(|item| eval_playbook_expr(item, values).as_bool().unwrap_or(false))),
        PlaybookExpr::Or { items } => DslValue::Bool(items.iter().any(|item| eval_playbook_expr(item, values).as_bool().unwrap_or(false))),
        PlaybookExpr::Truthy { expr } => DslValue::Bool(eval_playbook_expr(expr, values).as_bool().unwrap_or(false)),
        PlaybookExpr::Not { expr } => DslValue::Bool(!eval_playbook_expr(expr, values).as_bool().unwrap_or(false)),
        PlaybookExpr::Greater { left, right } => DslValue::Bool(compare_playbook_values(&eval_playbook_expr(left, values), &eval_playbook_expr(right, values)) == Some(std::cmp::Ordering::Greater)),
        PlaybookExpr::Less { left, right } => DslValue::Bool(compare_playbook_values(&eval_playbook_expr(left, values), &eval_playbook_expr(right, values)) == Some(std::cmp::Ordering::Less)),
        PlaybookExpr::Contains { left, right } => DslValue::Bool(playbook_value_contains(&eval_playbook_expr(left, values), &eval_playbook_expr(right, values))),
        PlaybookExpr::Add { left, right } => playbook_arithmetic(eval_playbook_expr(left, values), eval_playbook_expr(right, values), |left, right| left + right),
        PlaybookExpr::Subtract { left, right } => playbook_arithmetic(eval_playbook_expr(left, values), eval_playbook_expr(right, values), |left, right| left - right),
        PlaybookExpr::Multiply { left, right } => playbook_arithmetic(eval_playbook_expr(left, values), eval_playbook_expr(right, values), |left, right| left * right),
        PlaybookExpr::Divide { left, right } => playbook_arithmetic(eval_playbook_expr(left, values), eval_playbook_expr(right, values), |left, right| left / right),
        PlaybookExpr::Concat { items } => playbook_concat(items.iter().map(|item| playbook_text(&eval_playbook_expr(item, values), None))),
    }
}

/// 🔢️ Largest magnitude a calculation may reach.
pub const PLAYBOOK_NUMBER_LIMIT: f64 = 1.0e15;

/// ➗️ A missing or non-numeric operand, a division by zero and an overflow all give no value.
fn playbook_arithmetic(left: DslValue, right: DslValue, operation: impl Fn(f64, f64) -> f64) -> DslValue {
    let number = |value: &DslValue| matches!(value, DslValue::Number(_)).then(|| value.as_f64()).flatten();
    let result = number(&left).zip(number(&right)).map(|(left, right)| operation(left, right)).filter(|result| result.is_finite() && result.abs() < PLAYBOOK_NUMBER_LIMIT);
    match result {
        None => DslValue::Null,
        Some(result) if result.fract() == 0.0 => DslValue::Number(semio_framework_value::Number::Int(result as i64)),
        Some(result) => DslValue::float(result),
    }
}

/// 🔤️ A number as people read it: at most six decimals, no trailing zeros.
pub fn playbook_number_text(number: f64) -> String {
    let fixed = format!("{number:.6}");
    let trimmed = fixed.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" { "0".into() } else { trimmed.into() }
}

/// 🔤️ What one value contributes to joined text; a choice reads as its label, an unknown shape as nothing.
fn playbook_text(value: &DslValue, options: Option<&[PlaybookBlockOption]>) -> String {
    match value {
        DslValue::String(text) => options.into_iter().flatten().find(|option| &option.value == text).map_or_else(|| text.clone(), |option| option.label.clone()),
        DslValue::Number(_) => value.as_f64().map(playbook_number_text).unwrap_or_default(),
        DslValue::Array(items) => items.iter().map(|item| playbook_text(item, options)).filter(|text| !text.is_empty()).collect::<Vec<_>>().join(", "),
        DslValue::Object(members) => members.iter().find(|(name, _)| name == "other").and_then(|(_, other)| other.as_str()).unwrap_or_default().to_string(),
        _ => String::new(),
    }
}

fn playbook_concat(parts: impl Iterator<Item = String>) -> DslValue {
    let text: String = parts.collect();
    if text.is_empty() { DslValue::Null } else { DslValue::String(text) }
}

/// 🔎️ The blocks an expression reads, in the order it names them.
pub fn playbook_expr_references<'a>(expr: &'a PlaybookExpr, names: &mut Vec<&'a str>) {
    let mut pending = vec![expr];
    while let Some(expr) = pending.pop() {
        match expr {
            PlaybookExpr::Const { .. } => {}
            PlaybookExpr::Var { name } => names.push(name.as_str()),
            PlaybookExpr::Eq { left, right } | PlaybookExpr::Greater { left, right } | PlaybookExpr::Less { left, right } | PlaybookExpr::Contains { left, right } | PlaybookExpr::Add { left, right } | PlaybookExpr::Subtract { left, right } | PlaybookExpr::Multiply { left, right } | PlaybookExpr::Divide { left, right } => pending.extend([right.as_ref(), left.as_ref()]),
            PlaybookExpr::And { items } | PlaybookExpr::Or { items } | PlaybookExpr::Concat { items } => pending.extend(items.iter().rev()),
            PlaybookExpr::Truthy { expr } | PlaybookExpr::Not { expr } => pending.push(expr),
        }
    }
}

/// 🧮️ The value of the calculated block `target`. It reads only blocks before it, so neither a later nor a not yet settled hidden
/// answer can contribute.
fn playbook_calculation(steps: &[PlaybookStep], target: &str, expr: &PlaybookExpr, values: &PlaybookValues) -> DslValue {
    let mut names = Vec::new();
    playbook_expr_references(expr, &mut names);
    let mut earlier = PlaybookValues::new();
    for block in steps.iter().flat_map(|step| &step.blocks).take_while(|block| block.id != target) {
        if !names.contains(&block.id.as_str()) { continue; }
        if let Some(value) = values.get(&block.id) { retire_displaced_playbook_value(earlier.insert(block.id.clone(), value.clone())); }
    }
    let result = playbook_joined_or_evaluated(steps, expr, &earlier);
    earlier.retire_cold();
    result
}

/// 🔤️ Joined answers of choice questions read as their labels.
fn playbook_joined_or_evaluated(steps: &[PlaybookStep], expr: &PlaybookExpr, values: &PlaybookValues) -> DslValue {
    let PlaybookExpr::Concat { items } = expr else { return eval_playbook_expr(expr, values) };
    let mut answered = false;
    let parts: Vec<String> = items
        .iter()
        .map(|item| {
            let options = match item {
                PlaybookExpr::Var { name } => steps.iter().flat_map(|step| &step.blocks).find(|block| &block.id == name).and_then(|block| block.options.as_deref()),
                _ => None,
            };
            let text = playbook_text(&eval_playbook_expr(item, values), options);
            answered |= !text.is_empty() && !matches!(item, PlaybookExpr::Const { .. });
            text
        })
        .collect();
    if answered || items.iter().all(|item| matches!(item, PlaybookExpr::Const { .. })) { playbook_concat(parts.into_iter()) } else { DslValue::Null }
}

/// ⚖️ Numbers order as numbers and ISO text as text; every other pairing has no order.
fn compare_playbook_values(left: &DslValue, right: &DslValue) -> Option<std::cmp::Ordering> {
    match (left, right) {
        (DslValue::Number(_), DslValue::Number(_)) => left.as_f64()?.partial_cmp(&right.as_f64()?),
        (DslValue::String(left), DslValue::String(right)) if is_iso_temporal(left) && is_iso_temporal(right) => Some(left.cmp(right)),
        _ => None,
    }
}

/// 🗓️ The shapes `YYYY-MM-DD`, `HH:MM` and `YYYY-MM-DDTHH:MM`, the only text that orders.
fn is_iso_temporal(value: &str) -> bool {
    let shaped = |pattern: &str| value.len() == pattern.len() && value.bytes().zip(pattern.bytes()).all(|(byte, slot)| if slot == b'0' { byte.is_ascii_digit() } else { byte == slot });
    shaped("0000-00-00") || shaped("00:00") || shaped("0000-00-00T00:00")
}

/// 🔎️ Array membership or substring.
fn playbook_value_contains(left: &DslValue, right: &DslValue) -> bool {
    match (left, right) {
        (DslValue::Array(items), needle) => items.iter().any(|item| item == needle),
        (DslValue::String(text), DslValue::String(needle)) => text.contains(needle.as_str()),
        _ => false,
    }
}

pub fn is_block_visible(block: &PlaybookBlock, values: &PlaybookValues) -> bool {
    block.condition.as_ref().is_none_or(|expr| eval_playbook_expr(expr, values).as_bool().unwrap_or(false))
}

pub fn default_value_for_block(block: &PlaybookBlock) -> DslValue {
    match block.kind.as_str() {
        "text" | "longText" => block.default.clone().unwrap_or(DslValue::String(String::new())),
        "number" | "slider" => block.default.clone().or_else(|| block.min.map(DslValue::float)).unwrap_or(DslValue::float(0.0)),
        "boolean" => block.default.clone().unwrap_or(DslValue::Bool(false)),
        "single" => block.default.clone().or_else(|| block.options.as_ref().and_then(|options| options.first()).map(|option| DslValue::String(option.value.clone()))).unwrap_or(DslValue::String(String::new())),
        "multi" => block.default.clone().unwrap_or(DslValue::Array(vec![])),
        "date" | "color" => block.default.clone().unwrap_or(DslValue::String(String::new())),
        "vector" => {
            let values: Vec<DslValue> = block.fields.as_ref().map(|fields| fields.iter().map(|field| DslValue::float(field.value.unwrap_or(0.0))).collect()).unwrap_or_default();
            DslValue::Array(values)
        }
        "note" | "image" | "file" => DslValue::Null,
        _ if is_extension_block_kind(&block.kind) => block.params.clone().filter(dsl_object_nonempty).unwrap_or(DslValue::Object(vec![])),
        _ => DslValue::Null,
    }
}

/// 📄️ Whether the page is shown.
pub fn is_step_visible(step: &PlaybookStep, values: &PlaybookValues) -> bool {
    step.condition.as_ref().is_none_or(|expr| eval_playbook_expr(expr, values).as_bool().unwrap_or(false))
}

/// ❓️ The blocks of `step` that are shown; none on a hidden page.
pub fn visible_blocks<'a>(step: &'a PlaybookStep, values: &PlaybookValues) -> Vec<&'a PlaybookBlock> {
    if !is_step_visible(step, values) { return Vec::new(); }
    step.blocks.iter().filter(|block| is_block_visible(block, values)).collect()
}

/// 🫥️ The answers that count, owned by this guard: dropping it retires its ordered root.
pub struct PlaybookEffectiveValues(PlaybookValues);

impl std::ops::Deref for PlaybookEffectiveValues {
    type Target = PlaybookValues;
    fn deref(&self) -> &PlaybookValues { &self.0 }
}

impl Drop for PlaybookEffectiveValues {
    fn drop(&mut self) { std::mem::take(&mut self.0).retire_cold(); }
}

/// 🫥️ In document order, drops the answer of every hidden block before later conditions read it, and gives every shown
/// calculated block its value.
pub fn effective_values(steps: &[PlaybookStep], values: &PlaybookValues) -> PlaybookEffectiveValues {
    effective_values_where(steps, values, &|_| true)
}

/// 🧮️ [`effective_values`] that calculates only the calculated blocks `needed` names, so a caller pays for its dependencies only.
pub fn effective_values_where(steps: &[PlaybookStep], values: &PlaybookValues, needed: &dyn Fn(&str) -> bool) -> PlaybookEffectiveValues {
    let mut effective = PlaybookEffectiveValues(values.clone());
    for step in steps {
        settle_step(steps, step, &mut effective.0, needed);
    }
    effective
}

/// 👣️ Settles the answers of one page in place: hidden blocks lose theirs, calculated blocks get theirs.
pub fn settle_step(steps: &[PlaybookStep], step: &PlaybookStep, values: &mut PlaybookValues, needed: &dyn Fn(&str) -> bool) {
    let shown = is_step_visible(step, values);
    for block in &step.blocks {
        let visible = shown && is_block_visible(block, values);
        let calculated = block.kind == "calculated";
        if (!visible || calculated) && values.contains_key(&block.id) {
            if let Some(value) = values.remove(&block.id).and_then(semio_framework_value_ordered::ordered::Removal::into_owned) { FromValue::retire_decoded(value); }
        }
        if !visible || !calculated || !needed(&block.id) { continue; }
        let Some(expr) = &block.expression else { continue };
        let value = playbook_calculation(steps, &block.id, expr, values);
        if value != DslValue::Null { retire_displaced_playbook_value(values.insert(block.id.clone(), value)); }
    }
}

pub fn step_errors(step: &PlaybookStep, values: &PlaybookValues) -> Vec<PlaybookValidationError> {
    let mut errors = Vec::new();
    for block in visible_blocks(step, values) {
        if block.kind == "note" || block.kind == "image" {
            continue;
        }
        if !block.required.unwrap_or(false) {
            continue;
        }
        let value = values.get(&block.id);
        if is_extension_block_kind(&block.kind) {
            let empty = value.is_none_or(|value| !dsl_object_nonempty(value));
            if empty {
                errors.push(PlaybookValidationError { block_id: block.id.clone(), message: format!("{} is required", block.label) });
            }
            continue;
        }
        let missing = match value {
            None | Some(DslValue::Null) => true,
            Some(DslValue::String(text)) => text.is_empty(),
            Some(DslValue::Array(items)) => items.is_empty(),
            _ => false,
        };
        if missing {
            errors.push(PlaybookValidationError { block_id: block.id.clone(), message: format!("{} is required", block.label) });
        }
    }
    errors
}

pub fn can_advance(step: &PlaybookStep, values: &PlaybookValues) -> bool {
    step_errors(step, values).is_empty()
}

pub fn initial_values(spec: &PlaybookSpec, overrides: &PlaybookValues) -> PlaybookValues {
    let mut values = PlaybookValues::new();
    for block in flatten_playbook_blocks(spec) {
        retire_displaced_playbook_value(values.insert(block.id.clone(), default_value_for_block(block)));
    }
    for (key, value) in overrides {
        if values.contains_key(key) {
            retire_displaced_playbook_value(values.insert(key.clone(), value.clone()));
        }
    }
    values
}
//#endregion 🔖️Runtime

//#region 🔖️Dsl
// 🧬️ `pack::snapshot::ArtifactDsl` for `PlaybookSpec` is generated by the `dsl::DslArtifact` derive on its
// struct definition above (see {@link PlaybookSpec}) — no hand-rolled parser module. The mutation
// vocabulary (`PlaybookMutation` and its `dsl::DslOps`/`dsl::Mutations` derives) now lives in the
// plugin facet, not here — see ticket `26/08/12/SEMANTIC-MUTATIONS-OVERHAUL`.
//#endregion 🔖️Dsl

//#region 🔖️HandcraftedDocumentAndOpCodecs




//#endregion 🔖️HandcraftedDocumentAndOpCodecs

//#region 🔖️GenerationForms
pub mod generation_forms {
    //! 🧬️ Shared Generate-mode state, CRUD, and declarative UI helpers for answering a `PlaybookSpec` as
    //! a set of named "generations" (parameter presets) — moved here (from `semio-plugin`) since
    //! it is typed end-to-end on `PlaybookSpec`/`PlaybookBlock`, i.e. playbook-domain code, not SDK code.

    use super::{default_value_for_block, flatten_playbook_blocks, DslValue, FromValue, PlaybookBlock, PlaybookSpec, PlaybookValues, ToValue};
    use semio_ui_declaration::layout::ActionDescriptor;
    use semio_ui_locale::Label;
    use semio_ui_locale::Locale;
    use semio_ui_locale::LocalizedLabel;
    use semio_ui_locale::Terminology;
    
    use semio_ui_declaration::ui::UiNode;
    use semio_ui_declaration::ui::UiPresence;
    use semio_ui_declaration::ui::UiTreeActionPlacement;
    use semio_ui_declaration::ui::UiTreeItemAction;
    use semio_ui_declaration::ui::UiTreeItemNode;
    use semio_ui_declaration::ui::UiTreeNode;
    use semio_ui_declaration::ui::UiTreeSectionNode;

    //#region 🔖️Types
    #[derive(semio_framework_value::RetireOwned, Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone)]
    #[value(native_owned = "semio_framework_value_native_owned")]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[value(rename_all = "camelCase")]
    pub struct FormGeneration {
        pub id: String,
        pub name: String,
        pub values: PlaybookValues,
    }

    #[derive(semio_framework_value::RetireOwned, Clone, Debug, Default, PartialEq, ToValue, FromValue, semio_framework_value::CanonicalJsonTree, semio_framework_value::NativeReceive, semio_framework_value::RetainedClone)]
    #[value(native_owned = "semio_framework_value_native_owned")]
    #[canonical_json(owner = semio_framework_pack_json)]
    #[value(rename_all = "camelCase")]
    pub struct GenerationPlayState {
        #[value(default)]
        pub generations: Vec<FormGeneration>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub selected_generation_id: Option<String>,
        #[value(default, skip_serializing_if = "Option::is_none")]
        pub preview_text: Option<String>,
    }
    //#endregion 🔖️Types

    //#region 🔖️Crud
    fn next_generation_id(generations: &[FormGeneration]) -> String {
        format!("generation-{}", generations.len() + 1)
    }

    fn next_generation_name(generations: &[FormGeneration]) -> String {
        format!("Generation {}", generations.len() + 1)
    }

    pub fn initial_generation_values(spec: &PlaybookSpec) -> PlaybookValues {
        let mut values = PlaybookValues::new();
        for question in flatten_playbook_blocks(spec) {
            super::retire_displaced_playbook_value(values.insert(question.id.clone(), default_value_for_block(question)));
        }
        values
    }

    pub fn add_generation(state: &mut GenerationPlayState, spec: &PlaybookSpec) -> String {
        let id = next_generation_id(&state.generations);
        let name = next_generation_name(&state.generations);
        state.generations.push(FormGeneration { id: id.clone(), name, values: initial_generation_values(spec) });
        state.selected_generation_id = Some(id.clone());
        id
    }

    pub fn remove_generation(state: &mut GenerationPlayState, generation_id: &str) {
        let mut index = 0;
        while index < state.generations.len() {
            if state.generations[index].id == generation_id { FromValue::retire_decoded(state.generations.remove(index)); } else { index += 1; }
        }
        if state.selected_generation_id.as_deref() == Some(generation_id) {
            state.selected_generation_id = state.generations.first().map(|entry| entry.id.clone());
        }
    }

    pub fn rename_generation(state: &mut GenerationPlayState, generation_id: &str, name: &str) {
        if let Some(entry) = state.generations.iter_mut().find(|entry| entry.id == generation_id) {
            entry.name = name.to_string();
        }
    }

    pub fn select_generation(state: &mut GenerationPlayState, generation_id: &str) {
        if state.generations.iter().any(|entry| entry.id == generation_id) {
            state.selected_generation_id = Some(generation_id.to_string());
        }
    }

    pub fn selected_generation(state: &GenerationPlayState) -> Option<&FormGeneration> {
        let selected_id = state.selected_generation_id.as_deref()?;
        state.generations.iter().find(|entry| entry.id == selected_id)
    }

    pub fn selected_generation_mut(state: &mut GenerationPlayState) -> Option<&mut FormGeneration> {
        let selected_id = state.selected_generation_id.clone()?;
        state.generations.iter_mut().find(|entry| entry.id == selected_id)
    }

    pub fn update_generation_values(state: &mut GenerationPlayState, generation_id: &str, question_id: &str, value: DslValue) {
        if let Some(entry) = state.generations.iter_mut().find(|entry| entry.id == generation_id) {
            super::retire_displaced_playbook_value(entry.values.insert(question_id.to_string(), value));
        }
    }

    pub fn handle_generation_action(action: &str, args: Option<&DslValue>, state: &mut GenerationPlayState, spec: &PlaybookSpec, controller_id: &str) -> bool {
        match action {
            "addGeneration" => {
                add_generation(state, spec);
                true
            }
            "removeGeneration" => {
                if let Some(id) = args.and_then(|value| value.get("id")).and_then(|value| value.as_str()) {
                    remove_generation(state, id);
                }
                true
            }
            "selectGeneration" => {
                if let Some(id) = args.and_then(|value| value.get("id")).and_then(|value| value.as_str()) {
                    select_generation(state, id);
                }
                true
            }
            "renameGeneration" => {
                let id = args.and_then(|value| value.get("id")).and_then(|value| value.as_str());
                let name = args.and_then(|value| value.get("name")).and_then(|value| value.as_str());
                if let (Some(id), Some(name)) = (id, name) {
                    rename_generation(state, id, name);
                }
                true
            }
            "updateGenerationValues" => {
                if let Some(operations) = generation_operations(action, args, state, spec) {
                    for operation in operations {
                        apply_generation_mutation(state, &operation);
                    }
                }
                let _ = controller_id;
                true
            }
            _ => false,
        }
    }
    //#endregion 🔖️Crud

    //#region 🔖️Mutations
    /// 🧬️ Typed, invertible Generate-mode operation vocabulary. WS-F embeds this as a variant in
    /// `forms/module/procedural`'s own `Mutation` enum so generation edits flow through the document store with
    /// true inverses (replacing the in-place-mutating CRUD helpers as the document mutation surface).
    #[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
    #[value(tag = "kind", rename_all = "camelCase")]
    pub enum GenerationMutation {
        Add { generation: FormGeneration },
        Remove { id: String },
        Rename { id: String, name: String },
        UpdateValues { id: String, question_id: String, value: DslValue },
    }

    /// 🔢️ Reads an index from typed UI action arguments.
    pub fn generation_field_index(value: &DslValue) -> Option<u32> {
        let number = value.as_f64()?;
        (number.fract() == 0.0 && (0.0..=f64::from(u32::MAX)).contains(&number)).then_some(number as u32)
    }

    fn generation_answer(question: &PlaybookBlock, current: Option<&DslValue>, value: &DslValue, field_index: Option<&DslValue>) -> Option<DslValue> {
        let numeric = |value: &DslValue| value.as_f64().is_some_and(f64::is_finite);
        let vector = |value: &DslValue| value.as_array().is_some_and(|axes| {
            question.fields.as_ref().is_none_or(|fields| axes.len() == fields.len()) && axes.iter().all(numeric)
        });
        if let Some(index) = field_index.filter(|value| !matches!(value, DslValue::Null)) {
            if question.kind != "vector" || !numeric(value) {
                return None;
            }
            let index = generation_field_index(index)? as usize;
            let answer = current.filter(|value| vector(value)).cloned().unwrap_or_else(|| super::default_value_for_block(question));
            let DslValue::Array(mut axes) = answer else { return None };
            *axes.get_mut(index)? = value.clone();
            return Some(DslValue::Array(axes));
        }
        if matches!(question.kind.as_str(), "text" | "longText") {
            if let Some(pages) = value.as_array().filter(|pages| !pages.is_empty()) {
                let mut text = String::new();
                for page in pages {
                    for chunk in page.as_array().filter(|chunks| !chunks.is_empty())? {
                        text.push_str(chunk.as_str().filter(|chunk| !chunk.is_empty())?);
                    }
                }
                return Some(DslValue::String(text));
            }
        }
        let accepted = match question.kind.as_str() {
            "slider" | "number" => numeric(value),
            "boolean" => value.as_bool().is_some(),
            "text" | "longText" => value.as_str().is_some(),
            "single" => value.as_str().is_some_and(|selected| question.options.iter().flatten().any(|option| option.value == selected)),
            "vector" => vector(value),
            "note" | "image" => false,
            _ => true,
        };
        accepted.then(|| value.clone())
    }

    /// 🎛️ Maps a Generate-mode action id to the document operations it produces, or `None` for
    /// non-document (view) actions like `selectGeneration`. Pure — reads `state`/`spec` but mutates
    /// nothing; the caller applies the returned operations through its store.
    pub fn generation_operations(action: &str, args: Option<&DslValue>, state: &GenerationPlayState, spec: &PlaybookSpec) -> Option<Vec<GenerationMutation>> {
        let arg_str = |key: &str| args.and_then(|value| value.get(key)).and_then(DslValue::as_str).map(str::to_string);
        match action {
            "addGeneration" => Some(vec![GenerationMutation::Add { generation: FormGeneration { id: next_generation_id(&state.generations), name: next_generation_name(&state.generations), values: initial_generation_values(spec) } }]),
            "removeGeneration" => arg_str("id").map(|id| vec![GenerationMutation::Remove { id }]),
            "renameGeneration" => {
                let id = arg_str("id")?;
                let name = arg_str("name")?;
                Some(vec![GenerationMutation::Rename { id, name }])
            }
            "updateGenerationValues" => {
                let id = arg_str("generationId").or_else(|| state.selected_generation_id.clone())?;
                let question_id = arg_str("questionId")?;
                let args = args?;
                let question = flatten_playbook_blocks(spec).into_iter().find(|question| question.id == question_id)?;
                let generation = state.generations.iter().find(|entry| entry.id == id)?;
                let value = generation_answer(question, generation.values.get(&question_id), args.get("value")?, args.get("fieldIndex"))?;
                Some(vec![GenerationMutation::UpdateValues { id, question_id, value }])
            }
            _ => None,
        }
    }

    /// ▶️ Applies a {@link GenerationMutation} to `state` in place.
    pub fn apply_generation_mutation(state: &mut GenerationPlayState, operation: &GenerationMutation) {
        match operation {
            GenerationMutation::Add { generation } => {
                state.generations.push(generation.clone());
                state.selected_generation_id = Some(generation.id.clone());
            }
            GenerationMutation::Remove { id } => remove_generation(state, id),
            GenerationMutation::Rename { id, name } => rename_generation(state, id, name),
            GenerationMutation::UpdateValues { id, question_id, value } => update_generation_values(state, id, question_id, value.clone()),
        }
    }

    /// ↩️ Computes the inverse of a {@link GenerationMutation} from the pre-state `state`.
    pub fn invert_generation_operation(state: &GenerationPlayState, operation: &GenerationMutation) -> Vec<GenerationMutation> {
        match operation {
            GenerationMutation::Add { generation } => vec![GenerationMutation::Remove { id: generation.id.clone() }],
            GenerationMutation::Remove { id } => state.generations.iter().find(|entry| entry.id == *id).map(|entry| vec![GenerationMutation::Add { generation: entry.clone() }]).unwrap_or_default(),
            GenerationMutation::Rename { id, .. } => state.generations.iter().find(|entry| entry.id == *id).map(|entry| vec![GenerationMutation::Rename { id: id.clone(), name: entry.name.clone() }]).unwrap_or_default(),
            GenerationMutation::UpdateValues { id, question_id, .. } => state
                .generations
                .iter()
                .find(|entry| entry.id == *id)
                .map(|entry| vec![GenerationMutation::UpdateValues { id: id.clone(), question_id: question_id.clone(), value: entry.values.get(question_id).cloned().unwrap_or(DslValue::Null) }])
                .unwrap_or_default(),
        }
    }
    //#endregion 🔖️Mutations

    //#region 🔖️Render
    pub(crate) fn generation_action(controller_id: &str, action: &str, args: Option<DslValue>) -> ActionDescriptor {
        ActionDescriptor { controller_id: controller_id.into(), action: action.into(), args }
    }

    /// 🗣️ Chrome labels for the generations tree — localized at the call site via {@link Locale}/{@link Terminology}.
    fn generation_tree_label(key: &str, locale: Locale, terminology: Terminology) -> Label {
        let localized = LocalizedLabel::from_fn(|_terminology, locale| match (key, locale) {
            ("remove", Locale::De) => "Entfernen".into(),
            ("remove", _) => "Remove".into(),
            ("rename", Locale::De) => "Umbenennen".into(),
            ("rename", _) => "Rename".into(),
            ("generations", Locale::De) => "Generierungen".into(),
            ("generations", _) => "Generations".into(),
            ("add", Locale::De) => "Generierung hinzufügen".into(),
            ("add", _) => "Add Generation".into(),
            ("empty", Locale::De) => "(keine Generierungen)".into(),
            ("empty", _) => "(no generations)".into(),
            ("actions", Locale::De) => "Aktionen".into(),
            ("actions", _) => "Actions".into(),
            _ => key.into(),
        });
        Label::data(localized.resolve(terminology, locale).to_string())
    }

    pub fn render_generations_tree(controller_id: &str, surface_prefix: &str, generations: &[FormGeneration], selected_id: Option<&str>, locale: Locale, terminology: Terminology) -> UiNode {
        let items: Vec<UiTreeItemNode> = generations
            .iter()
            .map(|generation| {
                let mut actions = vec![UiTreeItemAction {
                    icon_id: "trash-2".into(),
                    label: Some(generation_tree_label("remove", locale, terminology)),
                    action: generation_action(controller_id, "removeGeneration", Some(DslValue::object([("id".to_string(), DslValue::String(generation.id.clone()))]))),
                    placement: Some(UiTreeActionPlacement::Menu),
                    disabled: false,
                    reason: None,
                }];
                actions.insert(
                    0,
                    UiTreeItemAction {
                        icon_id: "pencil".into(),
                        label: Some(generation_tree_label("rename", locale, terminology)),
                        action: generation_action(controller_id, "renameGeneration", Some(DslValue::object([("id".to_string(), DslValue::String(generation.id.clone())), ("name".to_string(), DslValue::String(format!("{} copy", generation.name)))]))),
                        placement: Some(UiTreeActionPlacement::Menu),
                        disabled: false,
                        reason: None,
                    },
                );
                UiTreeItemNode { tone: None, window: None, granularity: None,
                    id: format!("{surface_prefix}.generation.{}", generation.id),
                    label: Label::data(generation.name.clone()),
                    description: Some(format!("{} values", generation.values.len())),
                    icon_id: Some("layers".into()),
                    thumbnail: None,
                    presence: UiPresence::selected(selected_id == Some(generation.id.as_str())),
                    default_open: None,
                    action: Some(generation_action(controller_id, "selectGeneration", Some(DslValue::object([("id".to_string(), DslValue::String(generation.id.clone()))])))),
                    actions: Some(actions),
                    draggable: None,
                    drag_data: None,
                    items: None,
                    control: None,
                    content_lines: None,
                    inline_toolbar: None, detail: None,
                    dimmed: None,
                    menu: None,
                }
            })
            .collect();
        let mut sections = vec![UiTreeSectionNode { header_toolbar: None, window: None,
            id: format!("{surface_prefix}.generations"),
            label: Some(generation_tree_label("generations", locale, terminology)),
            default_open: Some(true),
            items: if items.is_empty() {
                vec![UiTreeItemNode { tone: None, window: None, granularity: None,
                    id: format!("{surface_prefix}.generations.empty"),
                    label: generation_tree_label("empty", locale, terminology),
                    description: None,
                    icon_id: None,
                    thumbnail: None,
                    presence: UiPresence::default(),
                    default_open: None,
                    action: None,
                    actions: None,
                    draggable: None,
                    drag_data: None,
                    items: None,
                    control: None,
                    content_lines: None,
                    inline_toolbar: None, detail: None,
                    dimmed: None,
                    menu: None,
                }]
            } else {
                items
            },
            presence: UiPresence::default(),
        }];
        sections.push(UiTreeSectionNode { header_toolbar: None, window: None,
            id: format!("{surface_prefix}.actions"),
            label: Some(generation_tree_label("actions", locale, terminology)),
            default_open: Some(true),
            items: vec![UiTreeItemNode { tone: None, window: None, granularity: None,
                id: format!("{surface_prefix}.add-generation"),
                label: generation_tree_label("add", locale, terminology),
                description: None,
                icon_id: Some("plus".into()),
                thumbnail: None,
                presence: UiPresence::default(),
                default_open: None,
                action: Some(generation_action(controller_id, "addGeneration", None)),
                actions: None,
                draggable: None,
                drag_data: None,
                items: None,
                control: None,
                content_lines: None,
                inline_toolbar: None, detail: None,
                dimmed: None,
                menu: None,
            }],
            presence: UiPresence::default(),
        });
        UiNode::Tree(UiTreeNode { presentation: Default::default(), sections, presence: UiPresence::default(), drop_action: None, menu: None, interaction_domain: None })
    }

    //#endregion 🔖️Render

    #[cfg(test)]
    include!("🧪️tests/🔬️generation-forms/🦀️.rs");
}
//#endregion 🔖️GenerationForms

//#region 🔖️BuilderKit
pub mod builder_kit {
    //! 🧩️ Shared strict-list, Blockly-like builder engine: generic step/block CRUD operation-builders and
    //! [`BlockListScene`] rendering, reused by `playbook-plugin` (standalone) and `forms-plugin`
    //! (embedded Blueprint mode). Block-kind-specific property editing stays with the host app. Moved
    //! here (from `semio-plugin`) since it is entirely playbook-domain code.

    use super::{DslValue, FromValue, PlaybookSpec};
    use semio_framework::ProgramContributionEntry;
    use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_declaration::ui::{BlockListScene, BlockPaletteEntry, SurfaceKind, UiComponentSceneNode, UiNode, UiPresence};
use semio_ui_declaration::IconName;

    //#region 🔖️Config
    #[derive(Clone, Debug)]
    pub struct PlaybookBuilderLabels {
        pub add_step: &'static str,
        pub remove_step: &'static str,
        pub move_up: &'static str,
        pub move_down: &'static str,
        pub add_block: &'static str,
    }

    pub const PLAYBOOK_BUILDER_LABELS_EN: PlaybookBuilderLabels = PlaybookBuilderLabels { add_step: "Add Step", remove_step: "Remove Step", move_up: "Move Up", move_down: "Move Down", add_block: "Add Block" };

    /// 🧩️ Configures the generic strict-list builder for a host app: an action-namespace prefix
    /// (used for element/surface ids so multiple embeddings don't collide), and its labels.
    #[derive(Clone, Debug)]
    pub struct PlaybookBuilderConfig {
        pub action_namespace: &'static str,
        pub controller_id: &'static str,
        pub labels: PlaybookBuilderLabels,
    }
    //#endregion 🔖️Config

    //#region 🔖️Render
    pub fn playbook_builder_action(config: &PlaybookBuilderConfig, action: &str, args: Option<DslValue>) -> ActionDescriptor {
        ActionDescriptor { controller_id: config.controller_id.into(), action: action.into(), args }
    }

    //#region 🔖️ContributionResolution
    /// 🗂️ Payload shape decoded from an open `topic_contributions` entry tagged `"playbook.blockKind"` —
    /// carries the `block_kind`/`label`/`icon_id` fields [`build_palette`]'s `extensions` parameter
    /// expects (see `semio-framework-manifest`'s `component.rs`).
    #[derive(FromValue)]
    #[value(rename_all = "camelCase")]
    struct BlockKindPayload {
        block_kind: String,
        label: String,
        icon_id: String,
    }

    /// 🧩️ Resolves a plugin's playbook block-kind palette entries from its manifest contributions'
    /// open `topic_contributions` entries tagged `"playbook.blockKind"` — decodes into the same
    /// `(block_kind, label, icon_id)` triple [`build_palette`]'s `extensions` parameter expects.
    pub fn resolve_block_kind_extensions(contributions: &[ProgramContributionEntry]) -> Vec<(String, String, String)> {
        contributions
            .iter()
            .filter_map(|entry| {
                let topic = entry.topic_contribution.as_ref().filter(|topic| topic.topic == "playbook.blockKind")?;
                let payload = topic.decode::<BlockKindPayload>().ok()?;
                Some((payload.block_kind, payload.label, payload.icon_id))
            })
            .collect()
    }
    //#endregion 🔖️ContributionResolution

    /// 🧩️ Builds the palette of insertable block kinds from a host app's built-in kinds plus any
    /// open `"playbook.blockKind"` topic-contributed modules — pass [`resolve_block_kind_extensions`]'s
    /// output, or a caller-resolved equivalent, as `extensions`.
    pub fn build_palette(builtin: &[(&str, &str, &str)], extensions: &[(String, String, String)]) -> Vec<BlockPaletteEntry> {
        let mut entries: Vec<BlockPaletteEntry> = builtin.iter().map(|(kind, label, icon_id)| BlockPaletteEntry { block_kind: (*kind).into(), label: (*label).into(), icon_id: (*icon_id).into() }).collect();
        entries.extend(extensions.iter().map(|(kind, label, icon_id)| BlockPaletteEntry { block_kind: kind.clone(), label: label.clone(), icon_id: IconName::from(icon_id.as_str()) }));
        entries
    }

    pub fn build_playbook_list_scene(spec: &PlaybookSpec, palette: &[BlockPaletteEntry], selected_id: Option<&str>) -> BlockListScene {
        BlockListScene {
            steps: spec.steps.iter().map(|step| semio_ui_declaration::ui::BlockListStep {
                id: step.id.clone(),title: step.title.clone(),description: step.description.clone(),target: None,block_offset: None,block_count: None,
                blocks: step.blocks.iter().map(|block| semio_ui_declaration::ui::BlockListBlock {
                    id: block.id.clone(),label: block.label.clone(),kind: block.kind.clone(),description: block.description.clone(),target: None,required: None,badges: None,preview: None,
                }).collect(),
            }).collect(),
            palette: palette.iter().map(|entry| semio_ui_declaration::ui::BlockListPaletteEntry {
                block_kind: entry.block_kind.clone(),label: entry.label.clone(),icon_id: entry.icon_id.as_str().to_owned(),group: None,
            }).collect(),
            selected_id: selected_id.map(String::from),
            dragging_id: None,
            domain_id: None,
            selected_ids: None,
            commands: None,
            row_extent: None,
            selected_count: None,
        }
    }

    /// 🧩️ Renders the strict-list Blockly-like builder as a [`SurfaceKind::BlockList`] component
    /// scene, handed off to the dedicated `block-list-host.tsx` React host for drag-and-drop.
    pub fn render_playbook_builder(surface_id: &str, spec: &PlaybookSpec, palette: &[BlockPaletteEntry], selected_id: Option<&str>, config: &PlaybookBuilderConfig) -> UiNode {
        UiNode::ComponentScene(UiComponentSceneNode {
            host_id: String::new(),
            surface_id: surface_id.into(),
            controller_id: config.controller_id.into(),
            component_kind: SurfaceKind::BlockList,
            pane_id: None,
            binding_id: None,
            presence: UiPresence::default(),
            canvas_2d: None,
            world_3d: None,
            node_graph: None,
            text_editor: None,
            table: None,
            paint_2d: None,
            virtual_file_system: None,
            tiled_map: None,
            board2d: None,
            icon_render: None,
            ink_canvas: None,
            graph_timeline: None,
            diff_view: None,
            event_feed: None,
            block_list: Some(build_playbook_list_scene(spec, palette, selected_id)),
            menu: None,
        })
    }
    //#endregion 🔖️Render

    #[cfg(test)]
    include!("🧪️tests/🔬️builder-kit/🦀️.rs");
}
//#endregion 🔖️BuilderKit

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[cfg(test)]
#[path = "🧪️tests/📖️playbook/🦀️.rs"]
mod package_tests;

#[path = "🚪️io/🦀️.rs"]
pub mod io;
