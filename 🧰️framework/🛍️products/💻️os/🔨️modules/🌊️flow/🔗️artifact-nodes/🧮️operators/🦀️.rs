//! 🧮️ The built-in operators `artifact.read`, `artifact.create` and `artifact.update`: pure evaluation states an
//! intent and passes on what is already recorded, it never touches an artifact.

use crate::ports::{ports, Direction, Node};
use neural_engine::{Atom, Cardinality, ChannelSpec, Dictionary, EvalError, Operator, OperatorImpl, OperatorInfo, OperatorPlanAdmission, Registry, RetainedCloneGrant, RetainedCloneProgress, Value};
use semio_framework_value::{DslValue, FromValue, ToValue, ValueError};

/// 🏷️ The dictionary schema of an evaluated intent.
pub const INTENT_SCHEMA: &str = "artifactIntent";

/// 🔒️ Starts the parameter and input port ids of a node's own settings; no mutation argument can start with it.
pub const OWN_PREFIX: char = '@';

fn refuse(en: &str, de: &str) -> EvalError {
    EvalError::InvalidInput(format!("{en} · {de}"))
}

fn atom(value: &Value) -> Option<&Atom> {
    match value {
        Value::Atom(atom) => Some(atom),
        Value::Dictionary(dictionary) => dictionary.get("value").and_then(Value::as_atom),
    }
}

fn text<'a>(input: &'a Dictionary, key: &str) -> Option<&'a str> {
    input.get(key).and_then(atom).and_then(Atom::as_str).filter(|text| !text.is_empty())
}

fn reference(input: &Dictionary, key: &str) -> Option<DslValue> {
    let value = input.get(key)?;
    let dictionary = value.as_dictionary()?;
    (dictionary.schema() == Some("artifact") && dictionary.get("artifactId").is_some()).then(|| value.to_value())
}

/// 🫧️ A scalar value schema (`number`, `text`, `boolean`) reaches the target as its bare value.
fn plain(value: &Value) -> DslValue {
    match value {
        Value::Dictionary(dictionary) if matches!(dictionary.schema(), Some("number" | "text" | "boolean")) => dictionary.get("value").map_or(DslValue::Null, ToValue::to_value),
        other => other.to_value(),
    }
}

fn arguments(input: &Dictionary) -> DslValue {
    DslValue::Object(input.keys().filter(|key| !key.starts_with('$') && !key.starts_with(OWN_PREFIX)).filter_map(|key| input.get(key).map(|value| (key.to_string(), plain(value)))).collect())
}

fn emit(output: Dictionary, key: &str, value: DslValue) -> Result<Dictionary, EvalError> {
    Ok(output.insert(key, Value::from_value(value)?))
}

fn word(value: &str) -> DslValue {
    DslValue::String(value.to_string())
}

fn applied(input: &Dictionary, mut output: Dictionary) -> Result<Dictionary, EvalError> {
    let revision = text(input, "@appliedRevision");
    if let Some(artifact) = input.get("@appliedArtifact") {
        output = emit(output, "artifact", artifact.to_value())?;
    }
    if let Some(revision) = revision {
        output = emit(output, "revision", word(revision))?;
    }
    emit(output, "applied", DslValue::Bool(revision.is_some()))
}

fn evaluate_read(input: &Dictionary) -> Result<Dictionary, EvalError> {
    let artifact = reference(input, "@artifact").ok_or_else(|| refuse("Choose an artifact to read", "Wähle ein Artefakt zum Lesen"))?;
    let mut output = emit(Dictionary::new(), "artifact", artifact)?;
    if let Some(content) = input.get("content") {
        output = emit(output, "content", content.to_value())?;
        if let Some(fields) = content.as_dictionary() {
            for key in fields.keys().filter(|key| !key.starts_with('$')) {
                if let Some(field) = fields.get(key) {
                    output = emit(output, &format!("field:{key}"), field.to_value())?;
                }
            }
        }
    }
    if let Some(revision) = text(input, "revision") {
        output = emit(output, "revision", word(revision))?;
    }
    Ok(output)
}

fn intent(input: &Dictionary, mut fields: Vec<(String, DslValue)>) -> Result<Dictionary, EvalError> {
    fields.push(("$schema".to_string(), word(INTENT_SCHEMA)));
    fields.push(("apply".to_string(), word(if text(input, "@apply") == Some("live") { "live" } else { "manual" })));
    fields.push(("inputs".to_string(), arguments(input)));
    applied(input, emit(Dictionary::new(), "intent", DslValue::Object(fields))?)
}

fn evaluate_create(input: &Dictionary) -> Result<Dictionary, EvalError> {
    let kind = text(input, "@kind").ok_or_else(|| refuse("Choose the kind of artifact to create", "Wähle die Art des neuen Artefakts"))?;
    let name = text(input, "@name").ok_or_else(|| refuse("Name the artifact to create", "Benenne das neue Artefakt"))?;
    let mut fields = vec![("op".to_string(), word("create")), ("kind".to_string(), word(kind)), ("name".to_string(), word(name))];
    fields.extend(text(input, "@mutation").filter(|mutation| !mutation.is_empty()).map(|mutation| ("mutation".to_string(), word(mutation))));
    intent(input, fields)
}

fn evaluate_update(input: &Dictionary) -> Result<Dictionary, EvalError> {
    let target = reference(input, "@artifact").ok_or_else(|| refuse("Choose an artifact to update", "Wähle ein Artefakt zum Ändern"))?;
    let mutation = text(input, "@mutation").ok_or_else(|| refuse("Choose a change to apply", "Wähle eine Änderung"))?;
    intent(input, vec![("op".to_string(), word("update")), ("target".to_string(), target), ("mutation".to_string(), word(mutation))])
}

struct ArtifactOperator(Node);

impl Operator for ArtifactOperator {
    fn evaluate(&self, input: &Dictionary) -> Result<Dictionary, EvalError> {
        match self.0 {
            Node::Read => evaluate_read(input),
            Node::Create => evaluate_create(input),
            Node::Update => evaluate_update(input),
        }
    }

    fn step_plan(&self, input: Dictionary, grant: RetainedCloneGrant) -> Result<(OperatorPlanAdmission, RetainedCloneProgress), (EvalError, Dictionary)> {
        OperatorPlanAdmission::immediate(input, grant)
    }

    fn next_plan_copy_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_plan_capacity_byte_demand(&self, _: &Dictionary, _: usize) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_plan_release_byte_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(0)
    }

    fn next_plan_depth_demand(&self, _: &Dictionary) -> Result<usize, ValueError> {
        Ok(1)
    }
}

fn channel(name: &str, value_type: &str) -> ChannelSpec {
    let channel = ChannelSpec::any(name).with_cardinality(Cardinality::ZeroOrOne);
    match value_type {
        "artifact" | "text" | "boolean" => channel.with_value_types(&[value_type]),
        _ => channel,
    }
}

fn info(node: Node, id: &str, name: &str, icon: &str, summary: &str) -> OperatorInfo {
    let declared = ports(node, None, None, &[]);
    let side = |direction: Direction| declared.iter().filter(|port| port.direction == direction).map(|port| channel(&port.id, &port.value_type)).collect::<Vec<_>>();
    let mut inputs = side(Direction::In);
    inputs.extend(["@apply", "@appliedArtifact", "@appliedRevision"].into_iter().filter(|_| node != Node::Read).map(|name| channel(name, if name == "@appliedArtifact" { "artifact" } else { "text" })));
    inputs.push(ChannelSpec::wildcard().with_cardinality(Cardinality::ZeroOrOne));
    let mut outputs = side(Direction::Out);
    outputs.extend((node != Node::Read).then(|| channel("intent", INTENT_SCHEMA)));
    outputs.push(ChannelSpec::wildcard().with_cardinality(Cardinality::ZeroOrOne));
    OperatorInfo { id: id.into(), extension: "artifact".into(), name: name.into(), abbreviation: name.chars().take(3).collect(), icon: icon.into(), summary: summary.into(), inputs, outputs, group: vec!["Artifacts".into()], ..Default::default() }
}

/// 📦️ Registers the three artifact operators.
pub fn register(registry: &mut Registry) {
    for (node, id, name, icon, summary) in [
        (Node::Read, "artifact.read", "Read Artifact", "emoji:📖️", "Reads another artifact"),
        (Node::Create, "artifact.create", "Create Artifact", "emoji:✨️", "Creates an artifact and keeps it up to date"),
        (Node::Update, "artifact.update", "Update Artifact", "emoji:✏️", "Changes another artifact"),
    ] {
        registry.register_operator(info(node, id, name, icon, summary), vec![OperatorImpl { schemas: Vec::new(), operator: Box::new(ArtifactOperator(node)) }], &[]);
    }
}
