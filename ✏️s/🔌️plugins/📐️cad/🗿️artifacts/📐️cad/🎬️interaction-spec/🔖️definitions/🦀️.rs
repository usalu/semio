//! 🔖️ Named definitions: an expression written once and referenced by name. Decoding a spec resolves every
//! reference to the index of an earlier definition, so cycles cannot exist.
//! @see [`super::DefinitionPass`]

use super::{CommitSpec, DisplaySpec, Expr, GuardSpec, InteractionProducesSpec, InteractionSpec, MachineSpec, SpatialInteractionConfig};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError, ValueRefusalKind};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub struct DefinitionSpec {
    pub name: String,
    pub value: Expr,
}

pub(super) fn derived(_index: &u32) -> bool {
    true
}

fn refused(message: &'static str) -> ValueError {
    ValueError::literal(ValueRefusalKind::InvalidValue, message)
}

fn resolve(value: &mut DslValue, known: &HashMap<String, u32>) -> Result<(), ValueError> {
    match value {
        DslValue::Array(items) => items.iter_mut().try_for_each(|item| resolve(item, known)),
        DslValue::Object(entries) => {
            let kind = entries.iter().find(|(key, _)| key == "kind").and_then(|(_, kind)| kind.as_str());
            match kind {
                Some("const") => Ok(()),
                Some("definition") => {
                    let name = entries.iter().find(|(key, _)| key == "name").and_then(|(_, name)| name.as_str()).ok_or_else(|| refused("a definition reference needs a name"))?;
                    let index = *known.get(name).ok_or_else(|| refused("a definition is unknown or declared later"))?;
                    entries.retain(|(key, _)| key != "index");
                    entries.push(("index".to_string(), DslValue::uint(u64::from(index))));
                    Ok(())
                }
                _ => entries.iter_mut().try_for_each(|(_, entry)| resolve(entry, known)),
            }
        }
        _ => Ok(()),
    }
}

fn declared(value: &mut DslValue) -> Result<HashMap<String, u32>, ValueError> {
    let mut known = HashMap::new();
    let DslValue::Object(entries) = value else { return Ok(known) };
    let Some((_, DslValue::Array(definitions))) = entries.iter_mut().find(|(key, _)| key == "definitions") else { return Ok(known) };
    for (index, definition) in definitions.iter_mut().enumerate() {
        let name = definition.get("name").and_then(DslValue::as_str).ok_or_else(|| refused("a definition needs a name"))?.to_string();
        resolve(definition, &known)?;
        if known.insert(name, u32::try_from(index).map_err(|_| refused("too many definitions"))?).is_some() {
            return Err(refused("a definition name is declared twice"));
        }
    }
    Ok(known)
}

impl FromValue for InteractionSpec {
    fn from_value(mut value: DslValue) -> Result<Self, ValueError> {
        let known = declared(&mut value)?;
        let DslValue::Object(mut entries) = value else { return Err(refused("an interaction spec is an object")) };
        for (key, entry) in &mut entries {
            if key != "definitions" {
                resolve(entry, &known)?;
            }
        }
        let mut take = |name: &str| entries.iter().position(|(key, _)| key == name).map(|at| entries.swap_remove(at).1);
        fn optional<T: FromValue + Default>(value: Option<DslValue>) -> Result<T, ValueError> {
            value.map_or_else(|| Ok(T::default()), T::from_value)
        }
        fn required<T: FromValue>(value: Option<DslValue>, message: &'static str) -> Result<T, ValueError> {
            T::from_value(value.ok_or_else(|| refused(message))?)
        }
        Ok(Self {
            id: required::<String>(take("id"), "an interaction needs an id")?,
            version: required::<String>(take("version"), "an interaction needs a version")?,
            label: optional(take("label"))?,
            key: optional(take("key"))?,
            produces: optional::<InteractionProducesSpec>(take("produces"))?,
            definitions: optional(take("definitions"))?,
            guards: optional::<Vec<GuardSpec>>(take("guards"))?,
            machine: required::<MachineSpec>(take("machine"), "an interaction needs a machine")?,
            display: optional::<DisplaySpec>(take("display"))?,
            interaction: optional::<SpatialInteractionConfig>(take("interaction"))?,
            commit: required::<CommitSpec>(take("commit"), "an interaction needs a commit")?,
        })
    }
}
