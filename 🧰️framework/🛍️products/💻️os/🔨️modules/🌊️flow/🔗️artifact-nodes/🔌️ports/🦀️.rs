//! 🔌️ Typed ports of the artifact nodes, taken from the runtime descriptors: Flow keeps no list of kinds.

use semio_framework_value_derive::{FromValue, ToValue};

/// 🔤️ A text in every supported language.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Label {
    pub en: String,
    pub de: String,
}

/// 🧱️ One typed field or mutation argument of a descriptor.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Field {
    pub id: String,
    #[value(rename = "type")]
    pub value_type: String,
    pub label: Label,
    #[value(default)]
    pub required: bool,
}

/// 🧬️ One typed mutation of a kind.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Mutation {
    pub id: String,
    pub label: Label,
    pub args: Vec<Field>,
}

/// 📇️ What the runtime declares about one artifact kind.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Descriptor {
    pub kind: String,
    pub fields: Vec<Field>,
    pub initial: Vec<Field>,
    pub mutations: Vec<Mutation>,
}

/// ↔️ Which side of the node a port sits on.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ToValue, FromValue)]
#[value(rename_all = "camelCase")]
pub enum Direction {
    In,
    Out,
}

/// 🔘️ One port of an artifact node.
#[derive(Clone, Debug, PartialEq, ToValue, FromValue)]
pub struct Port {
    pub id: String,
    pub direction: Direction,
    #[value(rename = "type")]
    pub value_type: String,
    pub required: bool,
    pub label: Label,
}

/// 🗂️ The three artifact nodes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Node {
    Read,
    Create,
    Update,
}

impl Node {
    /// 🏷️ The node of an operator id.
    pub fn of(operator: &str) -> Option<Self> {
        match operator {
            "artifact.read" => Some(Self::Read),
            "artifact.create" => Some(Self::Create),
            "artifact.update" => Some(Self::Update),
            _ => None,
        }
    }
}

fn fixed(id: &str, direction: Direction, value_type: &str, required: bool, en: &str, de: &str) -> Port {
    Port { id: id.into(), direction, value_type: value_type.into(), required, label: Label { en: en.into(), de: de.into() } }
}

/// 🧩️ The ports of `node`: `mutation` chooses the update's arguments, `opened` the fields a read node exposes.
pub fn ports(node: Node, descriptor: Option<&Descriptor>, mutation: Option<&str>, opened: &[String]) -> Vec<Port> {
    let artifact_in = fixed("@artifact", Direction::In, "artifact", true, "Artifact", "Artefakt");
    let artifact_out = fixed("artifact", Direction::Out, "artifact", false, "Artifact", "Artefakt");
    let revision = fixed("revision", Direction::Out, "text", false, "Revision", "Revision");
    let applied = fixed("applied", Direction::Out, "boolean", false, "Applied", "Angewendet");
    let inputs = |fields: &[Field]| fields.iter().map(|field| Port { id: field.id.clone(), direction: Direction::In, value_type: field.value_type.clone(), required: field.required, label: field.label.clone() }).collect::<Vec<_>>();
    let mut ports = Vec::new();
    match node {
        Node::Read => {
            ports.extend([artifact_in, artifact_out, fixed("content", Direction::Out, "dictionary", false, "Content", "Inhalt"), revision]);
            ports.extend(opened.iter().filter_map(|id| descriptor?.fields.iter().find(|field| field.id == *id)).map(|field| Port { id: format!("field:{}", field.id), direction: Direction::Out, value_type: field.value_type.clone(), required: false, label: field.label.clone() }));
        }
        Node::Create => {
            ports.extend([fixed("@kind", Direction::In, "text", true, "Kind", "Art"), fixed("@name", Direction::In, "text", true, "Name", "Name")]);
            ports.extend(descriptor.filter(|descriptor| !descriptor.mutations.is_empty()).map(|_| fixed("@mutation", Direction::In, "text", false, "Initial change", "Erste Änderung")));
            ports.extend(inputs(descriptor.map_or(&[][..], |descriptor| &descriptor.initial[..])));
            ports.extend(inputs(descriptor.and_then(|descriptor| descriptor.mutations.iter().find(|entry| Some(entry.id.as_str()) == mutation)).map_or(&[][..], |entry| &entry.args[..])));
            ports.extend([artifact_out, revision, applied]);
        }
        Node::Update => {
            ports.extend([artifact_in, fixed("@mutation", Direction::In, "text", true, "Mutation", "Mutation")]);
            ports.extend(inputs(descriptor.and_then(|descriptor| descriptor.mutations.iter().find(|entry| Some(entry.id.as_str()) == mutation)).map_or(&[][..], |entry| &entry.args[..])));
            ports.extend([artifact_out, revision, applied]);
        }
    }
    ports
}
