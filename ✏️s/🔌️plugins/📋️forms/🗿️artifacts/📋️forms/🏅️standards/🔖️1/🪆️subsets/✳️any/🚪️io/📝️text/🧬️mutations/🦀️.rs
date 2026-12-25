//! ⚡️ Forms artifact — the one-line op text of `FormMutation`: `verb field=value …`, one field per member of the event's JSON
//! projection in kebab case. Values are JSON literals plus `b"hex"` for octets, so quotes, line breaks, Unicode and empty
//! objects survive; errors name line and column. The grammar is the sibling `📖️.grammar.semio`.

pub use crate::mutations::FormMutation;

use semio_framework_value::{DslValue, FromValue, Number, ToValue};

//#region 📖️SemioGrammar
pub const COMPONENT_GRAMMAR_SEMIO: &str = include_str!("📖️.grammar.semio");
pub const COMPONENT_GRAMMAR_PATH: &str = concat!(module_path!(), "::📖️.grammar.semio");
//#endregion 📖️SemioGrammar

//#region 🔖️ValueText
/// 🪆️ Deepest nesting an op value may reach.
const MAX_DEPTH: usize = 128;

fn print_value(value: &DslValue, out: &mut String) {
    match value {
        DslValue::Null => out.push_str("null"),
        DslValue::Bool(flag) => out.push_str(if *flag { "true" } else { "false" }),
        DslValue::Number(Number::UInt(number)) => out.push_str(&number.to_string()),
        DslValue::Number(Number::Int(number)) => out.push_str(&number.to_string()),
        DslValue::Number(Number::Float(number)) => out.push_str(&format!("{number:?}")),
        DslValue::String(text) => out.push_str(&semio_framework_pack_json::to_json_string(text)),
        DslValue::Bytes(bytes) => {
            out.push_str("b\"");
            bytes.iter().for_each(|byte| out.push_str(&format!("{byte:02x}")));
            out.push('"');
        }
        DslValue::Array(items) => {
            out.push('[');
            for (index, item) in items.iter().enumerate() {
                if index > 0 { out.push(','); }
                print_value(item, out);
            }
            out.push(']');
        }
        DslValue::Object(members) => {
            out.push('{');
            for (index, (name, member)) in members.iter().enumerate() {
                if index > 0 { out.push(','); }
                out.push_str(&semio_framework_pack_json::to_json_string(name));
                out.push(':');
                print_value(member, out);
            }
            out.push('}');
        }
    }
}

/// 🧭️ Reads one op line and remembers where it is, so every refusal names its column.
struct Cursor<'a> {
    line: &'a str,
    at: usize,
}

type Refusal = (usize, String);

impl<'a> Cursor<'a> {
    fn rest(&self) -> &'a str {
        &self.line[self.at..]
    }
    fn take(&mut self, expected: char) -> bool {
        let found = self.rest().starts_with(expected);
        if found { self.at += expected.len_utf8(); }
        found
    }
    fn expect(&mut self, expected: char) -> Result<(), Refusal> {
        if self.take(expected) { Ok(()) } else { Err((self.at, format!("expected '{expected}'"))) }
    }
    fn space(&mut self) {
        while self.take(' ') {}
    }
    fn word(&mut self) -> &'a str {
        let rest = self.rest();
        let end = rest.find(|character: char| !(character.is_ascii_alphanumeric() || matches!(character, '-' | '+' | '.'))).unwrap_or(rest.len());
        self.at += end;
        &rest[..end]
    }
    fn string(&mut self) -> Result<String, Refusal> {
        let start = self.at;
        self.expect('"')?;
        let mut escaped = false;
        for (offset, character) in self.rest().char_indices() {
            if character == '"' && !escaped {
                self.at += offset + 1;
                return semio_framework_pack_json::from_json_str(&self.line[start..self.at], semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| (start, error.into_message()));
            }
            escaped = character == '\\' && !escaped;
        }
        Err((start, "unterminated string".into()))
    }
    fn value(&mut self, depth: usize) -> Result<DslValue, Refusal> {
        let start = self.at;
        if depth > MAX_DEPTH { return Err((start, "value nests too deeply".into())); }
        if self.rest().starts_with('"') { return self.string().map(DslValue::String); }
        if self.take('[') {
            let mut items = Vec::new();
            while !self.take(']') {
                if !items.is_empty() { self.expect(',')?; }
                items.push(self.value(depth + 1)?);
            }
            return Ok(DslValue::Array(items));
        }
        if self.take('{') {
            let mut members: Vec<(String, DslValue)> = Vec::new();
            let mut names = std::collections::HashSet::new();
            while !self.take('}') {
                if !members.is_empty() { self.expect(',')?; }
                let at = self.at;
                let name = self.string()?;
                if !names.insert(name.clone()) { return Err((at, format!("duplicate member {name:?}"))); }
                self.expect(':')?;
                members.push((name, self.value(depth + 1)?));
            }
            return Ok(DslValue::Object(members));
        }
        let word = self.word();
        match word {
            "null" => Ok(DslValue::Null),
            "true" => Ok(DslValue::Bool(true)),
            "false" => Ok(DslValue::Bool(false)),
            "b" => {
                let hex = self.string()?;
                if hex.len() % 2 != 0 || !hex.bytes().all(|byte| byte.is_ascii_hexdigit()) { return Err((start, "octets are pairs of hex digits".into())); }
                Ok(DslValue::Bytes((0..hex.len()).step_by(2).filter_map(|index| u8::from_str_radix(&hex[index..index + 2], 16).ok()).collect()))
            }
            _ => {
                let number = if word.contains(['.', 'e', 'E']) { word.parse().ok().filter(|number: &f64| number.is_finite()).map(Number::Float) } else if word.starts_with('-') { word.parse().ok().map(Number::Int) } else { word.parse().ok().map(Number::UInt) };
                number.map(DslValue::Number).ok_or_else(|| (start, format!("not a value: {word:?}")))
            }
        }
    }
}
//#endregion 🔖️ValueText

//#region 🔖️OpText
fn kebab(name: &str) -> String {
    name.chars().flat_map(|character| character.is_ascii_uppercase().then_some('-').into_iter().chain([character.to_ascii_lowercase()])).collect()
}

fn camel(name: &str) -> String {
    let mut upper = false;
    name.chars().filter_map(|character| {
        if character == '-' {
            upper = true;
            return None;
        }
        Some(if std::mem::take(&mut upper) { character.to_ascii_uppercase() } else { character })
    }).collect()
}

fn print_forms_mutation(mutation: &FormMutation) -> String {
    let DslValue::Object(members) = mutation.to_value() else { unreachable!("an event projects to an object") };
    let mut out = String::new();
    for (name, value) in &members {
        if name == "mutation" {
            if let DslValue::String(tag) = value { out.insert_str(0, &kebab(tag)); }
            continue;
        }
        out.push(' ');
        out.push_str(&kebab(name));
        out.push('=');
        print_value(value, &mut out);
    }
    out
}

fn parse_forms_mutation(line: &str) -> Result<FormMutation, Refusal> {
    let mut cursor = Cursor { line, at: 0 };
    let verb = cursor.word();
    if !crate::mutations::KINDS.contains(&verb) { return Err((0, format!("unknown verb {verb:?}"))); }
    let mut members = vec![("mutation".to_string(), DslValue::String(camel(verb)))];
    let mut columns = Vec::new();
    while !cursor.rest().is_empty() {
        cursor.expect(' ')?;
        cursor.space();
        let at = cursor.at;
        let name = camel(cursor.word());
        if name.is_empty() || members.iter().any(|(member, _)| *member == name) { return Err((at, "expected a new field name".into())); }
        cursor.expect('=')?;
        let value = cursor.value(0)?;
        columns.push((name.clone(), at, value != DslValue::Null));
        members.push((name, value));
    }
    let mutation = FormMutation::from_value(DslValue::Object(members)).map_err(|error| {
        let message = error.into_message();
        let at = columns.iter().find(|(name, _, _)| message.contains(name.as_str())).map_or(line.len(), |(_, at, _)| *at);
        (at, message)
    })?;
    let DslValue::Object(known) = mutation.to_value() else { unreachable!("an event projects to an object") };
    match columns.iter().find(|(name, _, present)| *present && !known.iter().any(|(member, _)| member == name)) {
        Some((name, at, _)) => Err((*at, format!("unknown field {name:?}"))),
        None => Ok(mutation),
    }
}

impl protocol::OpText for FormMutation {
    fn print_op(&self) -> String {
        print_forms_mutation(self)
    }
    fn parse_op(line: &str) -> Result<Self, semio_framework_diagnostic::TextError> {
        parse_forms_mutation(line).map_err(|(at, message)| {
            let column = u32::try_from(line[..at].chars().count() + 1).unwrap_or(u32::MAX);
            semio_framework_diagnostic::TextError::new(semio_framework_value::ValueRefusalKind::InvalidValue, message, semio_framework_diagnostic::TextSpan::at(1, column))
        })
    }
}
//#endregion 🔖️OpText

//#region 🔖️OpBinaryCodec








//#endregion 🔖️OpBinaryCodec

//#region 🔖️DemoCases
/// 🧪️ One representative value per variant — reused by the round-trip law test below.
#[cfg(any(test, feature = "testkit"))]
pub fn demo_mutation_cases() -> Vec<FormMutation> {
    use crate::mutations::{
        change_block_field::mutation::{BlockField, ChangeBlockField}, change_form_setting::mutation::{ChangeFormSetting, FormSetting}, change_form_title::mutation::ChangeFormTitle, change_step_condition::mutation::ChangeStepCondition,
        change_step_description::mutation::ChangeStepDescription, create_block::mutation::CreateBlock, create_step::mutation::CreateStep, delete_block::mutation::DeleteBlock, delete_step::mutation::DeleteStep,
        move_block_to_step::mutation::MoveBlockToStep, rename_step::mutation::RenameStep, reorder_step::mutation::ReorderStep, replace_block::mutation::ReplaceBlock,
    };
    use crate::{FormQuestion, FormStep};
    let step = FormStep { id: "s1".into(), title: "Step One".into(), description: Some("A \"quoted\" description".into()), blocks: Vec::new(), condition: None };
    let block = FormQuestion {
        id: "b1".into(),
        label: "Block One".into(),
        kind: "text".into(),
        description: None,
        required: Some(true),
        placeholder: None,
        default: None,
        min: None,
        max: None,
        step: None,
        unit: None,
        text: None,
        options: None,
        fields: None,
        schema: None,
        src: None,
        accept: None,
        example_id: None,
        params: None,
        condition: None,
        rules: None,
        appearance: None,
        allow_other: None,
        rows: None,
        alt: None,
        expression: None,
        score: None,
    };
    vec![
        FormMutation::CreateStep(CreateStep { step: step.clone(), index: Some(0) }),
        FormMutation::DeleteStep(DeleteStep { id: "s1".into() }),
        FormMutation::ReorderStep(ReorderStep { id: "s1".into(), before_id: Some("s2".into()) }),
        FormMutation::RenameStep(RenameStep { id: "s1".into(), new_title: "New Title".into(), expected: None }),
        FormMutation::ChangeStepDescription(ChangeStepDescription { id: "s1".into(), new_description: Some("desc".into()), expected: None }),
        FormMutation::CreateBlock(CreateBlock { step_id: "s1".into(), block: block.clone(), index: None }),
        FormMutation::DeleteBlock(DeleteBlock { step_id: "s1".into(), id: "b1".into() }),
        FormMutation::MoveBlockToStep(MoveBlockToStep { step_id: "s1".into(), block_id: "b1".into(), to_step_id: "s2".into(), before_id: None }),
        FormMutation::ReplaceBlock(ReplaceBlock { step_id: "s1".into(), block, expected: None }),
        FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b1".into(), change: BlockField::Min(Some(2.5)), expected: None }),
        FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b1".into(), change: BlockField::Description(None), expected: None }),
        FormMutation::ChangeBlockField(ChangeBlockField { block_id: "b1".into(), change: BlockField::Options(Some(vec![crate::FormQuestionOption { value: "a".into(), label: "A \"quoted\" option".into(), src: None }])), expected: None }),
        FormMutation::ChangeFormTitle(ChangeFormTitle { new_title: None, expected: None }),
        FormMutation::ChangeStepCondition(ChangeStepCondition { id: "s1".into(), new_condition: Some(crate::playbook::PlaybookExpr::Var { name: "line\nbreak \"世界\"".into() }), expected: None }),
        FormMutation::ChangeFormSetting(ChangeFormSetting { change: FormSetting::Welcome(Some(Default::default())), expected: None }),
    ]
}
//#endregion 🔖️DemoCases

//#region 🧪️Tests
#[cfg(test)]
#[path = "🧪️tests/🔬️unit/🦀️.rs"]
mod tests;
//#endregion 🧪️Tests

#[allow(unused_imports)]
mod mutations_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::{FormsDiff, FormsSnapshot};
use protocol::Mutation;

/// 📥️ Decodes the internally-tagged (`{"mutation": "<camelCaseVariant>", …}`) projection the
/// committed `<slug>/🧪️tests/<fixture>/🦠️mutation/🔣️.json` vectors carry.
// 🚫️async: E1 pure codec helper (file verified I/O-free) — see R9
pub fn decode_form_mutation_json(text: &str) -> Result<FormMutation, String> {
    semio_framework_pack_json::from_json_str(text, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.into_message())
}
}
pub use mutations_codec::*;

#[allow(unused_imports)]
mod mutations_wire_codec {
use super::*;
use crate::standards::v1::subsets::any::schema::mutations::*;
use crate::{FormsDiff, FormsSnapshot};
use protocol::Mutation;

/// 🌱 Seeds the working-scene cache behind this snapshot's composed `s.stdio.semio.value` `structure` child handle from a committed
/// `[FormStep]` JSON document, and hands back what it decoded.
///
/// This subset's persisted snapshot holds only the child HANDLE; the live rows behind it are an
/// ephemeral, session-side scene that a fresh process has never populated. A committed
/// `📸️snapshot/⬅️before/🔣️.json` vector is therefore only HALF of a before-state, and the
/// other half lives today in each leaf's own `🧪️tests/<fixture>/🦀️.rs` as a Rust literal.
/// An external conformance host cannot reach that, so this bridge lets the scene half travel as
/// DATA — the exhaustive `🌵️mutate-forms-1` case carries it in its own `Examples` table, with the leaf
/// it was read from cited there. The right long-term fix is to commit the scene beside the snapshot
/// as a fixture file of its own; until then this is the seam that makes the vectors runnable.
// 🚫️async: E1 pure computation over an in-memory snapshot, consumed from a synchronous external test host — see R9
pub fn seed_form_scene_json(snapshot: &mut FormsSnapshot, steps_json: &str) -> Result<Vec<crate::FormStep>, String> {
    let steps: Vec<crate::FormStep> = semio_framework_pack_json::from_json_str(steps_json, semio_framework_pack_json::JsonMemberPolicy::Reject).map_err(|error| error.into_message())?;
    crate::replace_forms_steps(snapshot, steps.clone());
    Ok(steps)
}
}
pub use mutations_wire_codec::*;
