//! 🧬️ Rewriting diff schema — sparse typed delta over the artifact: keyed element deltas for the rule graph, a sparse
//! working-graph document diff and keyed map deltas for the parameter bindings and the rule layout.

use semio_framework_graph_manifest::PropertyValue;

use crate::standards::v1::subsets::any::schema::rule::{keyed, put_keyed, Keyed, ParameterSpec, Rule, RuleAssignment, RuleEdge, RuleGroup, RuleNode, RuleStrategy};
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;
use ::semio_framework_schema::ArtifactSchema;
use protocol::{ColdDiffAlgebra, ColdMutationDiff, DiffAlgebra, MutationDiff};
use replication::{MapDelta, MapEntryOperation};
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::diff::JackDiff;
use semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot;

//#region 🔖️Diff
/// 🔺️ Sparse typed delta for the rewriting artifact; persistent entries apply via [`MutationDiff`](protocol::MutationDiff).
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase", default)]
#[artifact_schema(id = "s.trinity.rewriting")]
pub struct RewritingDiff {
    #[state(artifact)]
    pub working_graph: Option<JackDiff>,
    #[state(artifact)]
    pub rule: Option<RulePatch>,
    #[state(artifact)]
    pub parameter_bindings: Option<MapDelta<PropertyValue>>,
    #[state(artifact)]
    pub rule_layout: Option<MapDelta<LayoutPoint>>,
}
//#endregion 🔖️Diff

//#region 🔖️Patches
/// 🕳️ Tri-state decode of every `Option<Option<T>>` patch slot: a missing key is the unchanged slot (`None`) and a PRESENT
/// `null` is the clear `Some(None)`, never the unchanged slot the blanket `Option<T>` decode would fold it into.
fn deserialize_double_option<T: semio_framework_value::FromValue>(value: semio_framework_value::DslValue) -> Result<Option<Option<T>>, semio_framework_value::ValueError> {
    <Option<T> as semio_framework_value::FromValue>::from_value(value).map(Some)
}

/// 🩹️ Sparse patch over the rule graph: one keyed delta per collection, so edits of different elements merge.
#[derive(Clone, Debug, Default, PartialEq, value_derive::ToValue, value_derive::FromValue)]
#[value(rename_all = "camelCase", default)]
pub struct RulePatch {
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub nodes: Option<MapDelta<RuleNode>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub edges: Option<MapDelta<RuleEdge>>,
    #[value(default, skip_serializing_if = "Option::is_none", deserialize_with = "deserialize_double_option")]
    pub condition: Option<Option<String>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub groups: Option<MapDelta<RuleGroup>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub assignments: Option<MapDelta<RuleAssignment>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub parameters: Option<MapDelta<ParameterSpec>>,
    #[value(default, skip_serializing_if = "Option::is_none")]
    pub strategy: Option<RuleStrategy>,
}

/// 🗝️ One keyed rule collection as the target of a [`MapDelta`].
struct Keyset<'a, T>(&'a mut Vec<T>);

impl<T: Keyed> replication::mutation::MapDeltaTarget<T> for Keyset<'_, T> {
    fn contains_key(&self, key: &str) -> bool {
        keyed(self.0, key).is_some()
    }
    fn set_owned(&mut self, _key: String, value: T) {
        put_keyed(self.0, value);
    }
    fn remove_owned(&mut self, key: &str) {
        self.0.retain(|item| item.key() != key);
    }
}

fn apply_keyed<T: Keyed + Clone>(delta: &Option<MapDelta<T>>, items: &mut Vec<T>, member: &'static str) -> protocol::MutationApplyResult<()> {
    match delta {
        Some(delta) => delta.apply_onto(&mut Keyset(items)).map_err(|error| error.under([member])),
        None => Ok(()),
    }
}

impl RulePatch {
    pub fn is_empty(&self) -> bool {
        self.nodes.as_ref().is_none_or(MapDelta::is_empty) && self.edges.as_ref().is_none_or(MapDelta::is_empty) && self.condition.is_none() && self.groups.as_ref().is_none_or(MapDelta::is_empty) && self.assignments.as_ref().is_none_or(MapDelta::is_empty) && self.parameters.as_ref().is_none_or(MapDelta::is_empty) && self.strategy.is_none()
    }
    fn write_into(&self, rule: &mut Rule) -> protocol::MutationApplyResult<()> {
        apply_keyed(&self.nodes, &mut rule.nodes, "nodes")?;
        apply_keyed(&self.edges, &mut rule.edges, "edges")?;
        if let Some(condition) = &self.condition {
            rule.condition = condition.clone();
        }
        apply_keyed(&self.groups, &mut rule.groups, "groups")?;
        apply_keyed(&self.assignments, &mut rule.assignments, "assignments")?;
        apply_keyed(&self.parameters, &mut rule.parameters, "parameters")?;
        if let Some(strategy) = &self.strategy {
            rule.strategy = strategy.clone();
        }
        Ok(())
    }
    fn absorb(&mut self, later: Self) {
        MapDelta::absorb_optional(&mut self.nodes, later.nodes);
        MapDelta::absorb_optional(&mut self.edges, later.edges);
        if later.condition.is_some() {
            self.condition = later.condition;
        }
        MapDelta::absorb_optional(&mut self.groups, later.groups);
        MapDelta::absorb_optional(&mut self.assignments, later.assignments);
        MapDelta::absorb_optional(&mut self.parameters, later.parameters);
        if later.strategy.is_some() {
            self.strategy = later.strategy;
        }
    }
    fn inverse(&self, base: &Rule) -> Self {
        Self {
            nodes: self.nodes.as_ref().map(|delta| invert_map(delta, &base.nodes)),
            edges: self.edges.as_ref().map(|delta| invert_map(delta, &base.edges)),
            condition: self.condition.as_ref().map(|_| base.condition.clone()),
            groups: self.groups.as_ref().map(|delta| invert_map(delta, &base.groups)),
            assignments: self.assignments.as_ref().map(|delta| invert_map(delta, &base.assignments)),
            parameters: self.parameters.as_ref().map(|delta| invert_map(delta, &base.parameters)),
            strategy: self.strategy.as_ref().map(|_| base.strategy.clone()),
        }
    }
}
//#endregion 🔖️Patches

//#region 🔖️MapAlgebra
/// 🗂️ Read access to a sorted keyed map a [`MapDelta`] edits.
trait MapView<V> {
    fn view_get(&self, key: &str) -> Option<&V>;
}

impl MapView<PropertyValue> for semio_framework_graph_manifest::PropertyBag {
    fn view_get(&self, key: &str) -> Option<&PropertyValue> {
        self.get(key)
    }
}

impl MapView<LayoutPoint> for crate::standards::v1::subsets::any::schema::layout::RuleLayout {
    fn view_get(&self, key: &str) -> Option<&LayoutPoint> {
        self.get(key)
    }
}

/// 🔁️ The negative map delta: every key the delta touches goes back to the value `base` held there, or is removed when
/// `base` held none.
fn invert_map<V: Clone, M: MapView<V>>(delta: &MapDelta<V>, base: &M) -> MapDelta<V> {
    let mut inverse = MapDelta::default();
    for (key, entry) in delta.entries() {
        if matches!(entry.operation(), MapEntryOperation::Reject) {
            continue;
        }
        inverse.absorb(match base.view_get(key) {
            Some(old) => MapDelta::set(key.clone(), old.clone()),
            None => MapDelta::remove(key.clone()),
        });
    }
    inverse
}

impl<T: Keyed> MapView<T> for Vec<T> {
    fn view_get(&self, key: &str) -> Option<&T> {
        keyed(self, key)
    }
}

//#endregion 🔖️MapAlgebra

impl MutationDiff<RewritingSnapshot> for RewritingDiff {}

impl protocol::ColdMutationDiff<RewritingSnapshot> for RewritingDiff {
    fn absorb(&mut self, other: Self) {
        match (&mut self.working_graph, other.working_graph) {
            (Some(earlier), Some(next)) => ColdMutationDiff::<JackSnapshot>::absorb(earlier, next),
            (slot @ None, next) => *slot = next,
            (Some(_), None) => {}
        }
        match (&mut self.rule, other.rule) {
            (Some(earlier), Some(next)) => earlier.absorb(next),
            (slot @ None, next) => *slot = next,
            (Some(_), None) => {}
        }
        MapDelta::absorb_optional(&mut self.parameter_bindings, other.parameter_bindings);
        MapDelta::absorb_optional(&mut self.rule_layout, other.rule_layout);
    }

    fn apply(&self, unpublished: &mut RewritingSnapshot, capability: protocol::ApplyCapability) -> protocol::MutationApplyResult<()> {
        let snapshot = &*unpublished;
        let mut next = snapshot.clone();
        if let Some(graph) = &self.working_graph {
            ColdMutationDiff::<JackSnapshot>::apply(graph, &mut next.working_graph, capability).map_err(|error| error.under(["workingGraph"]))?;
        }
        if let Some(patch) = &self.rule {
            patch.write_into(&mut next.rule).map_err(|error| error.under(["rule"]))?;
        }
        if let Some(bindings) = &self.parameter_bindings {
            bindings.apply_onto(&mut next.parameter_bindings).map_err(|error| error.under(["parameterBindings"]))?;
        }
        if let Some(layout) = &self.rule_layout {
            layout.apply_onto(&mut next.rule_layout).map_err(|error| error.under(["ruleLayout"]))?;
        }
        *unpublished = next;
        Ok(())
    }
}

impl DiffAlgebra<RewritingSnapshot> for RewritingDiff {
    fn is_empty(&self) -> bool {
        self.working_graph.as_ref().is_none_or(|graph| DiffAlgebra::<JackSnapshot>::is_empty(graph)) && self.rule.as_ref().is_none_or(RulePatch::is_empty) && self.parameter_bindings.as_ref().is_none_or(MapDelta::is_empty) && self.rule_layout.as_ref().is_none_or(MapDelta::is_empty)
    }
}

impl protocol::ColdDiffAlgebra<RewritingSnapshot> for RewritingDiff {
    fn inverse(&self, base: &RewritingSnapshot) -> Self {
        Self {
            working_graph: self.working_graph.as_ref().map(|graph| ColdDiffAlgebra::<JackSnapshot>::inverse(graph, &base.working_graph)),
            rule: self.rule.as_ref().map(|patch| patch.inverse(&base.rule)),
            parameter_bindings: self.parameter_bindings.as_ref().map(|delta| invert_map(delta, &base.parameter_bindings)),
            rule_layout: self.rule_layout.as_ref().map(|delta| invert_map(delta, &base.rule_layout)),
        }
    }
}


