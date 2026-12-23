//! 🧬️ Rewriting artifact schema — every field of the artifact with its state class.

use ::semio_framework_schema::ArtifactSchema;
pub use semio_s_artifact_trinity_rewriting_layout::standards::v1::subsets::any::schema::layout;
use layout::RuleLayout;

//#region 🔖️Artifact
/// 🧬️ Rewriting document state owned by the artifact.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, ArtifactSchema)]
#[value(rename_all = "camelCase")]
#[artifact_schema(id = "s.trinity.rewriting")]
pub struct RewritingArtifact {
    #[state(artifact)]
    #[child(kind="s.stdio.semio")]
    pub working_graph: semio_s_artifact_trinity_jack::standards::v1::subsets::any::schema::snapshot::JackSnapshot,
    #[state(artifact)]
    pub rule: Rule,
    #[state(artifact)]
    pub parameter_bindings: semio_framework_graph_manifest::PropertyBag,
    #[state(artifact)]
    pub rule_layout: RuleLayout,
}
//#endregion 🔖️Artifact

//#region 🔖️Conversions
impl Default for RewritingArtifact {
    fn default() -> Self {
        Self { working_graph: Default::default(), rule: Default::default(), parameter_bindings: Default::default(), rule_layout: Default::default() }
    }
}

impl RewritingArtifact {
    /// 📸️ Persisted subset.
    pub fn to_snapshot(&self) -> crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot {
        crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot { working_graph: self.working_graph.clone(), rule: self.rule.clone(), parameter_bindings: self.parameter_bindings.clone(), rule_layout: self.rule_layout.clone() }
    }

    /// 🧬️ Builds the artifact from its document snapshot.
    pub fn from_snapshot(snapshot: crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot) -> Self {
        Self { working_graph: snapshot.working_graph, rule: snapshot.rule, parameter_bindings: snapshot.parameter_bindings, rule_layout: snapshot.rule_layout }
    }

    /// 🔄 Writes persistent fields from a snapshot into this artifact.
    pub fn set_snapshot(&mut self, snapshot: crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot) {
        self.working_graph = snapshot.working_graph;
        self.rule = snapshot.rule;
        self.parameter_bindings = snapshot.parameter_bindings;
        self.rule_layout = snapshot.rule_layout;
    }
}
//#endregion 🔖️Conversions

//#region 🔖️Descriptor
/// 🧬️ Descriptor for `s.trinity.rewriting` — twenty handcrafted schema leaves.
pub fn rewriting_artifact_schema_descriptor() -> ::semio_framework_schema_registry::ArtifactSchemaDescriptor {
    ::semio_framework_schema_registry::ArtifactSchemaDescriptor {
        id: "s.trinity.rewriting",
        artifact: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🦀️.rs"), typescript: include_str!("🟦️.ts"), graphql: include_str!("🔗️.graphql"), json_schema: include_str!("🔣️.json"), proto: include_str!("🛰️.proto")
        },
        snapshot: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("📸️snapshot/🦀️.rs"),
            typescript: include_str!("📸️snapshot/🟦️.ts"),
            graphql: include_str!("📸️snapshot/🔗️.graphql"),
            json_schema: include_str!("📸️snapshot/🔣️.json"),
            proto: include_str!("📸️snapshot/🛰️.proto"),
        },
        diff: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🔺️diff/🦀️.rs"),
            typescript: include_str!("🔺️diff/🟦️.ts"),
            graphql: include_str!("🔺️diff/🔗️.graphql"),
            json_schema: include_str!("🔺️diff/🔣️.json"),
            proto: include_str!("🔺️diff/🛰️.proto"),
        },
        mutations: ::semio_framework_schema_registry::FacetLeaves {
            rust: include_str!("🧬️mutations/🦀️.rs"),
            typescript: include_str!("🧬️mutations/🟦️.ts"),
            graphql: include_str!("🧬️mutations/🔗️.graphql"),
            json_schema: include_str!("🧬️mutations/🔣️.json"),
            proto: include_str!("🧬️mutations/🛰️.proto"),
        },
    }
}
//#endregion 🔖️Descriptor

//#region 🔖️RuleApplication
pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::rule;
use rule::Rule;

//#endregion 🔖️RuleApplication

//#region 📐️RuleGraphSlots
/// 📐️ Every rule node variable with its default position: key order, four per row, 220 units apart and 160 between rows.
pub fn rule_graph_slots(rule: &Rule) -> Vec<(String, LayoutPoint)> {
    rule.nodes.iter().enumerate().map(|(index, node)| (node.var.clone(), LayoutPoint { x: (index % 4) as f64 * 220.0, y: (index / 4) as f64 * 160.0 })).collect()
}

/// 📍️ Where the rule node `var` sits on `snapshot`: its `rule_layout` point, else its default slot; `None` for a variable that
/// names no node of the rule.
pub fn rule_graph_position(snapshot: &crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot, var: &str) -> Option<LayoutPoint> {
    let default = rule_graph_slots(&snapshot.rule).into_iter().find(|(slot, _)| slot == var).map(|(_, point)| point)?;
    Some(snapshot.rule_layout.get(var).copied().unwrap_or(default))
}
//#endregion 📐️RuleGraphSlots

//#region 🏗️DerivedConstruction

//#endregion 🏗️DerivedConstruction

//#region 🧐️DerivedAnalysis

//#endregion 🧐️DerivedAnalysis

//#region 🧬️DerivedArtifactFacets

//#endregion 🧬️DerivedArtifactFacets

//#region 🔁️Re-exports
/// 🔁️ The model record the rule graph slots are made of, imported from its owner.
use crate::standards::v1::subsets::any::schema::model::LayoutPoint;
//#endregion 🔁️Re-exports
