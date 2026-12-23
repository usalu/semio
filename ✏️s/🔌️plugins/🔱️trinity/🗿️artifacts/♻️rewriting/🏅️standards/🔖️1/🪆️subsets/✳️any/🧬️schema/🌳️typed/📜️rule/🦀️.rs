//! 📜️ The persisted rule record: one rule graph whose elements carry a role. Left and right are views of it.
use semio_framework_graph_manifest::PropertyValue;

/// 🎭️ Which sides of the rule draw an element.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RuleRole {
    #[default]
    Preserve,
    Delete,
    Create,
    Forbid,
}

/// 🧭️ The direction a pattern port asks for.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RulePortDirection {
    #[default]
    In,
    Out,
    Undirected,
}

/// 🔌️ A named port of a rule node.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RulePort {
    pub id: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub direction: Option<RulePortDirection>,
}

/// ⚪️ A rule graph node, keyed by its variable.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleNode {
    pub var: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub role: RuleRole,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub ensure: bool,
    pub ports: Vec<RulePort>,
}

/// 📍️ One end of a rule edge.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleEndpoint {
    pub node: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub port: Option<String>,
}

/// ➰️ A rule graph edge, keyed by its variable.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleEdge {
    pub var: String,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub kind: Option<String>,
    pub role: RuleRole,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
    pub ensure: bool,
    pub directed: bool,
    pub source: RuleEndpoint,
    pub target: RuleEndpoint,
}

/// 🖊️ A property assignment, keyed by variable and property; `expression` is Jack expression text.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleAssignment {
    pub var: String,
    pub property: String,
    pub expression: String,
}

/// 🔢️ The declared type of a rule parameter.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum ParameterKind {
    #[default]
    String,
    Number,
    Boolean,
}

/// 🎚️ A declared rule parameter.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct ParameterSpec {
    pub name: String,
    pub kind: ParameterKind,
    pub default: PropertyValue,
}

/// 🔁️ How often a rule is applied.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RuleMode {
    #[default]
    Once,
    All,
    Exhaustive,
}

/// 🪓️ What deleting a node with unmatched edges does.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslScalar, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub enum RuleDangling {
    #[default]
    Delete,
    Refuse,
}

/// 🚧️ The budget of one run.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleLimits {
    pub steps: u32,
    pub elements: u32,
    pub matches: u32,
}

impl Default for RuleLimits {
    fn default() -> Self {
        Self { steps: 1_000, elements: 16_384, matches: 4_096 }
    }
}

/// ♟️ The application strategy of a rule.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct RuleStrategy {
    pub mode: RuleMode,
    pub dangling: RuleDangling,
    pub injective: bool,
    pub limits: RuleLimits,
}

impl Default for RuleStrategy {
    fn default() -> Self {
        Self { mode: RuleMode::Once, dangling: RuleDangling::Delete, injective: true, limits: RuleLimits::default() }
    }
}

/// 📜️ One rule graph. Its collections are kept in key order: nodes and edges by variable, assignments by variable and property, parameters by name.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_dsl_record_derive::DslReceiving, semio_framework_value::RetainedClone, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(rename_all = "camelCase")]
pub struct Rule {
    pub nodes: Vec<RuleNode>,
    pub edges: Vec<RuleEdge>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub condition: Option<String>,
    pub assignments: Vec<RuleAssignment>,
    pub parameters: Vec<ParameterSpec>,
    pub strategy: RuleStrategy,
}

/// 🔑️ An element of a keyed rule collection.
pub trait Keyed {
    fn key(&self) -> String;
}

impl Keyed for RuleNode {
    fn key(&self) -> String {
        self.var.clone()
    }
}

impl Keyed for RuleEdge {
    fn key(&self) -> String {
        self.var.clone()
    }
}

impl Keyed for RuleAssignment {
    fn key(&self) -> String {
        assignment_key(&self.var, &self.property)
    }
}

impl Keyed for ParameterSpec {
    fn key(&self) -> String {
        self.name.clone()
    }
}

/// 🗝️ The key of one assignment; variables and properties hold no `.`.
pub fn assignment_key(var: &str, property: &str) -> String {
    format!("{var}.{property}")
}

/// 🔍️ The element of a keyed collection with `key`.
pub fn keyed<'a, T: Keyed>(items: &'a [T], key: &str) -> Option<&'a T> {
    items.iter().find(|item| item.key() == key)
}

/// 📥️ Replaces the element with the same key, else inserts it in key order.
pub fn put_keyed<T: Keyed>(items: &mut Vec<T>, item: T) {
    let key = item.key();
    match items.iter().position(|other| other.key() == key) {
        Some(at) => items[at] = item,
        None => {
            let at = items.iter().position(|other| other.key() > key).unwrap_or(items.len());
            items.insert(at, item);
        }
    }
}

/// 🔤️ Whether `text` can name a variable, parameter or property in the Jack expression language.
pub fn is_identifier(text: &str) -> bool {
    let mut bytes = text.bytes();
    bytes.next().is_some_and(|first| first.is_ascii_alphabetic() || first == b'_') && bytes.all(|byte| byte.is_ascii_alphanumeric() || byte == b'_')
}

impl Rule {
    /// ⚪️ The node with variable `var`.
    pub fn node(&self, var: &str) -> Option<&RuleNode> {
        keyed(&self.nodes, var)
    }

    /// ➰️ The edge with variable `var`.
    pub fn edge(&self, var: &str) -> Option<&RuleEdge> {
        keyed(&self.edges, var)
    }

    /// 🔎️ Whether a node or edge already uses `var`.
    pub fn declares(&self, var: &str) -> bool {
        self.node(var).is_some() || self.edge(var).is_some()
    }
}

/// ⚖️ Whether an edge of this role can join these two nodes: a preserved edge needs preserved ends, a deleted edge ends on the
/// left side, a created edge ends on the right side, and a forbidden edge ends on the left side or in its own forbidden group.
pub fn edge_role_fits(edge: &RuleEdge, source: &RuleNode, target: &RuleNode) -> bool {
    [source, target].into_iter().all(|end| match edge.role {
        RuleRole::Preserve => end.role == RuleRole::Preserve,
        RuleRole::Delete => matches!(end.role, RuleRole::Preserve | RuleRole::Delete),
        RuleRole::Create => matches!(end.role, RuleRole::Preserve | RuleRole::Create),
        RuleRole::Forbid => matches!(end.role, RuleRole::Preserve | RuleRole::Delete) || (end.role == RuleRole::Forbid && end.group == edge.group),
    })
}

/// 🧰️ The default value of every parameter of a rule, keyed by parameter name.
pub fn default_parameter_bindings(rule: &Rule) -> semio_framework_graph_manifest::PropertyBag {
    rule.parameters.iter().map(|parameter| (parameter.name.clone(), parameter.default.clone())).collect()
}

semio_framework_value::artifact_retire_leaf!(RuleRole);
semio_framework_value::artifact_retire_leaf!(RulePortDirection);
semio_framework_value::artifact_retire_leaf!(ParameterKind);
semio_framework_value::artifact_retire_leaf!(RuleMode);
semio_framework_value::artifact_retire_leaf!(RuleDangling);
semio_framework_value::artifact_retire_struct!(RulePort { id, kind, direction });
semio_framework_value::artifact_retire_struct!(RuleNode { var, kind, role, group, ensure, ports });
semio_framework_value::artifact_retire_struct!(RuleEndpoint { node, port });
semio_framework_value::artifact_retire_struct!(RuleEdge { var, kind, role, group, ensure, directed, source, target });
semio_framework_value::artifact_retire_struct!(RuleAssignment { var, property, expression });
semio_framework_value::artifact_retire_struct!(ParameterSpec { name, kind, default });
semio_framework_value::artifact_retire_struct!(RuleLimits { steps, elements, matches });
semio_framework_value::artifact_retire_struct!(RuleStrategy { mode, dangling, injective, limits });
semio_framework_value::artifact_retire_struct!(Rule { nodes, edges, condition, assignments, parameters, strategy });
