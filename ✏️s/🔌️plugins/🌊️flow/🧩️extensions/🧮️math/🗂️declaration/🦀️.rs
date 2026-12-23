//! 🗂️ Declaration vocabulary of the Math operators: channels with their shared value schemas and one registration path.

use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, Operator, OperatorImpl, OperatorInfo, Registry, Value};

/// 🔢️ Value schemas that carry a single number.
pub(super) const NUMBER: &[&str] = &["number"];
/// 🧭️ Value schemas that carry x, y and z coordinates.
pub(super) const COORDINATES: &[&str] = &["vector", "point"];
/// ➕️ Value schemas that add and subtract accept.
pub(super) const ADDABLE: &[&str] = &["number", "point", "vector"];

/// 🔌️ A channel with its three short names, its wire name and its value schemas.
pub(super) fn channel(code: &str, abbreviation: &str, name: &str, full_name: &str, types: &[&str]) -> ChannelSpec {
    ChannelSpec::named(code, abbreviation, name, full_name).with_value_types(types)
}

/// 🔢️ A number input with its default.
pub(super) fn number(code: &str, abbreviation: &str, name: &str, full_name: &str, default: f64) -> ChannelSpec {
    channel(code, abbreviation, name, full_name, NUMBER).with_default(Value::Dictionary(Dictionary::with_schema("number").insert("value", Value::Atom(Atom::Decimal(default)))))
}

/// ☑️ A boolean input with its default.
pub(super) fn boolean(code: &str, abbreviation: &str, name: &str, full_name: &str, default: bool) -> ChannelSpec {
    channel(code, abbreviation, name, full_name, &["boolean"]).with_default(Value::Dictionary(Dictionary::with_schema("boolean").insert("value", Value::Atom(Atom::Boolean(default)))))
}

/// 🔤️ A text input with its default.
pub(super) fn text(code: &str, abbreviation: &str, name: &str, full_name: &str, default: &str) -> ChannelSpec {
    channel(code, abbreviation, name, full_name, &["text"]).with_default(Value::Dictionary(Dictionary::with_schema("text").insert("value", Value::Atom(Atom::String(default.into())))))
}

/// 🧭️ A point or vector input with its default coordinates; `schema` names the schema of the default.
pub(super) fn coordinates(code: &str, abbreviation: &str, name: &str, full_name: &str, schema: &str, [x, y, z]: [f64; 3]) -> ChannelSpec {
    let default = Dictionary::with_schema(schema).insert("x", Value::Atom(Atom::Decimal(x))).insert("y", Value::Atom(Atom::Decimal(y))).insert("z", Value::Atom(Atom::Decimal(z)));
    channel(code, abbreviation, name, full_name, COORDINATES).with_default(Value::Dictionary(default))
}

/// ↔️ A domain input with its default bounds.
pub(super) fn domain(code: &str, abbreviation: &str, name: &str, full_name: &str, from: f64, to: f64) -> ChannelSpec {
    let default = Dictionary::with_schema("domain").insert("from", Value::Atom(Atom::Decimal(from))).insert("to", Value::Atom(Atom::Decimal(to)));
    channel(code, abbreviation, name, full_name, &["domain"]).with_default(Value::Dictionary(default))
}

/// 📃️ A list channel with the schemas of its items.
pub(super) fn list(code: &str, abbreviation: &str, name: &str, full_name: &str, items: &[&str]) -> ChannelSpec {
    channel(code, abbreviation, name, full_name, &["list"]).with_item_types(items).with_cardinality(Cardinality::ZeroOrMore)
}

/// 📇️ Catalogue identity of one operator.
pub(super) struct Declaration {
    pub id: &'static str,
    pub name: &'static str,
    pub abbreviation: &'static str,
    pub icon: &'static str,
    pub group: &'static str,
    pub summary: &'static str,
}

impl Declaration {
    /// 📇️ The catalogue record with its channels.
    pub(super) fn info(&self, inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>) -> OperatorInfo {
        OperatorInfo { id: self.id.into(), extension: "math".into(), name: self.name.into(), abbreviation: self.abbreviation.into(), icon: format!("emoji:{}", self.icon), summary: self.summary.into(), group: vec![self.group.into()], inputs, outputs, ..Default::default() }
    }

    /// 📥️ Registers an operator: its typed signatures plus a fallback that reads any input and names what is wrong with it.
    pub(super) fn register(&self, registry: &mut Registry, inputs: Vec<ChannelSpec>, outputs: Vec<ChannelSpec>, signatures: &[&[&str]], produces: &[&str], operator: fn() -> Box<dyn Operator>) {
        register_signatures(registry, self.info(inputs, outputs), signatures, produces, operator);
    }
}

/// 📥️ Registers a prepared record with its typed signatures and the fallback implementation.
pub(super) fn register_signatures(registry: &mut Registry, info: OperatorInfo, signatures: &[&[&str]], produces: &[&str], operator: fn() -> Box<dyn Operator>) {
    let typed = signatures.iter().filter(|signature| !signature.is_empty()).map(|signature| OperatorImpl { schemas: signature.iter().map(|schema| (*schema).to_string()).collect(), operator: operator() });
    let implementations = typed.chain([OperatorImpl { schemas: Vec::new(), operator: operator() }]).collect();
    registry.register_operator(info, implementations, produces);
}
