//! 🔤️ Picked text typed by the mutation input it writes: a picker sends the wire token of an option, the declared input schema decides whether that is text, a number or a yes/no value.

use super::{mutation_inputs, parse_path, NormEditRules, PathSegment};
use semio_framework::ArgSchema;
use semio_framework_value::DslValue;

/// 🧬️ The declared schema and nullability of the leaf `segments` addresses below one input.
pub(super) fn leaf_of(schema: ArgSchema, nullable: bool, segments: &[PathSegment]) -> Option<(ArgSchema, bool)> {
    let Some((segment, rest)) = segments.split_first() else { return Some((schema, nullable)) };
    match (schema, segment) {
        (ArgSchema::Object { fields }, PathSegment::Field(name)) => {
            let field = fields.into_iter().find(|field| field.key() == *name)?;
            leaf_of(field.schema, field.nullable, rest)
        }
        (ArgSchema::Array { items, .. }, PathSegment::Index(_) | PathSegment::Id(_)) => leaf_of(*items, false, rest),
        _ => None,
    }
}

/// 🔤️ `text` as the value `schema` declares: a JSON number for a number, a whole one for an integer, `true` or `false` for a yes/no value, the text itself for every other schema; a text that is no clean value of the declared type is refused naming `path`.
pub fn typed_text(schema: &ArgSchema, path: &str, text: &str) -> Result<DslValue, String> {
    let wanted = match schema {
        ArgSchema::Number { integer: true, .. } => "a whole number",
        ArgSchema::Number { .. } => "a number",
        ArgSchema::Boolean => "true or false",
        _ => return Ok(DslValue::String(text.to_owned())),
    };
    let read = if text.trim() == text { semio_framework_pack_json::from_json_str::<DslValue>(text, semio_framework_pack_json::JsonMemberPolicy::Reject).ok() } else { None };
    match (schema, read) {
        (ArgSchema::Number { integer: true, .. }, Some(DslValue::Number(number))) if number.is_integer() => Ok(DslValue::Number(number)),
        (ArgSchema::Number { integer: false, .. }, Some(DslValue::Number(number))) if number.as_f64().is_finite() => Ok(DslValue::float(number.as_f64())),
        (ArgSchema::Boolean, Some(DslValue::Bool(on))) => Ok(DslValue::Bool(on)),
        _ => Err(format!("'{path}' takes {wanted}, not '{text}'")),
    }
}

impl NormEditRules {
    /// 🧬️ The schema and nullability the mutation input declares for the leaf at `path`, whatever the document holds there; `None` where no setter or no declared input reaches it.
    pub fn declared_leaf<D, M: protocol::Mutation<D>>(&self, path: &str) -> Option<(ArgSchema, bool)> {
        let binding = self.setter_binding(path)?;
        let input = mutation_inputs::<D, M>(binding.rule.kind).ok()?.into_iter().find(|input| input.key() == binding.rule.value)?;
        let relative = if binding.relative.is_empty() { Vec::new() } else { parse_path(&binding.relative).ok()? };
        leaf_of(input.schema, input.nullable, &relative)
    }

    /// 🔤️ The value a picked `text` writes at `path`, typed by [`NormEditRules::declared_leaf`]; only this one leaf is read, never the document.
    pub fn picked_value<D, M: protocol::Mutation<D>>(&self, path: &str, text: &str) -> Result<DslValue, String> {
        self.declared_leaf::<D, M>(path).map_or_else(|| Ok(DslValue::String(text.to_owned())), |(schema, _)| typed_text(&schema, path, text))
    }
}
