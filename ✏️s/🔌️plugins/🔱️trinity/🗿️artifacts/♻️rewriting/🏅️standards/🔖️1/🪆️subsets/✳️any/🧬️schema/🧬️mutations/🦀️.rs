//! ♻️ `trinity.rewrite.rule` semantic mutation aggregate — the parent lane edits the rule's own members.
//!
//! Every variant wraps the payload owned by its direct `<mutation>/🦀️.rs` leaf. The working graph lives in the composed
//! `workingGraph` child (`s.stdio.semio@v1/graph`); every relative working-graph edit is a child-lane leaf of that shared
//! vocabulary (design §20.15), so no parent leaf reads the child — `edit-working-graph` replaces the whole child handle.

use crate::standards::v1::subsets::any::schema::diff::RewritingDiff;
use crate::standards::v1::subsets::any::schema::snapshot::RewritingSnapshot;

pub use crate::standards::v1::subsets::any::schema::mutations::change_parameter_binding::{change_parameter_binding, ChangeParameterBinding};
pub use crate::standards::v1::subsets::any::schema::mutations::change_rule_layout_point::{change_rule_layout_point, ChangeRuleLayoutPoint};
pub use crate::standards::v1::subsets::any::schema::mutations::edit_working_graph::{edit_working_graph, EditWorkingGraph};
pub use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::RemoveParameterBinding;
pub use crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::RemoveRuleLayoutPoint;
pub use crate::standards::v1::subsets::any::schema::mutations::drag_rule_nodes::DragRuleNodes;
pub use crate::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::{RuleLayoutPlacement, SetRuleLayoutPoints};
pub use crate::standards::v1::subsets::any::schema::mutations::create_rule_node::{create_rule_node, CreateRuleNode};
pub use crate::standards::v1::subsets::any::schema::mutations::change_rule_node::{change_rule_node, ChangeRuleNode};
pub use crate::standards::v1::subsets::any::schema::mutations::delete_rule_node::{delete_rule_node, DeleteRuleNode};
pub use crate::standards::v1::subsets::any::schema::mutations::create_rule_edge::{create_rule_edge, CreateRuleEdge};
pub use crate::standards::v1::subsets::any::schema::mutations::change_rule_edge::{change_rule_edge, ChangeRuleEdge};
pub use crate::standards::v1::subsets::any::schema::mutations::delete_rule_edge::{delete_rule_edge, DeleteRuleEdge};
pub use crate::standards::v1::subsets::any::schema::mutations::rename_rule_variable::{rename_rule_variable, RenameRuleVariable};
pub use crate::standards::v1::subsets::any::schema::mutations::edit_condition::{edit_condition, EditCondition};
pub use crate::standards::v1::subsets::any::schema::mutations::set_assignment::{set_assignment, SetAssignment};
pub use crate::standards::v1::subsets::any::schema::mutations::remove_assignment::{remove_assignment, RemoveAssignment};
pub use crate::standards::v1::subsets::any::schema::mutations::set_parameter_spec::{set_parameter_spec, SetParameterSpec};
pub use crate::standards::v1::subsets::any::schema::mutations::remove_parameter_spec::{remove_parameter_spec, RemoveParameterSpec};
pub use crate::standards::v1::subsets::any::schema::mutations::change_strategy::{change_strategy, ChangeStrategy};
pub use semio_s_artifact_trinity_rewriting_model::standards::v1::subsets::any::schema::mutations::support;
pub(crate) use support::{offset_text};


//#region 🔖️Aggregate
/// 🧮️ Semantic rewrite-rule mutation vocabulary.
#[derive(Clone, Debug, PartialEq, value_derive::ToValue, value_derive::FromValue, semio_framework_dsl_record_derive::DslEnum, semio_framework_dsl_record_derive::DslReceiving, dsl::Mutations, semio_framework_value::RetireOwned, semio_framework_value::CanonicalJsonTree)]
#[canonical_json(owner = semio_framework_pack_json)]
#[value(tag = "mutation", rename_all = "camelCase")]
#[mutations(snapshot = RewritingSnapshot, diff = RewritingDiff, schema = "s.trinity.rewriting", reference = RewritingSnapshot, reference_diff = RewritingDiff)]
pub enum RewriteRuleMutation {
    EditWorkingGraph(EditWorkingGraph),
    CreateRuleNode(CreateRuleNode),
    ChangeRuleNode(ChangeRuleNode),
    DeleteRuleNode(DeleteRuleNode),
    CreateRuleEdge(CreateRuleEdge),
    ChangeRuleEdge(ChangeRuleEdge),
    DeleteRuleEdge(DeleteRuleEdge),
    RenameRuleVariable(RenameRuleVariable),
    EditCondition(EditCondition),
    SetAssignment(SetAssignment),
    RemoveAssignment(RemoveAssignment),
    SetParameterSpec(SetParameterSpec),
    RemoveParameterSpec(RemoveParameterSpec),
    ChangeStrategy(ChangeStrategy),
    ChangeParameterBinding(ChangeParameterBinding),
    RemoveParameterBinding(RemoveParameterBinding),
    ChangeRuleLayoutPoint(ChangeRuleLayoutPoint),
    RemoveRuleLayoutPoint(RemoveRuleLayoutPoint),
    DragRuleNodes(DragRuleNodes),
    SetRuleLayoutPoints(SetRuleLayoutPoints),
}
//#endregion 🔖️Aggregate


//#region 🧪️StructuralCorrespondence
#[cfg(test)]
#[path = "🧪️tests/🔬️structural-correspondence/🦀️.rs"]
mod structural_correspondence_tests;
//#endregion 🧪️StructuralCorrespondence

//#region 🔖️ConcreteBuilders
/// 🏗️ Builder of the `drag_rule_nodes` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn drag_rule_nodes(targets: Vec<String>, dx: f64, dy: f64) -> RewriteRuleMutation {
    crate::standards::v1::subsets::any::schema::mutations::drag_rule_nodes::drag_rule_nodes::<RewriteRuleMutation>(targets, dx, dy)
}

/// 🏗️ Builder of the `remove_parameter_binding` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn remove_parameter_binding(key: String) -> RewriteRuleMutation {
    crate::standards::v1::subsets::any::schema::mutations::remove_parameter_binding::remove_parameter_binding::<RewriteRuleMutation>(key)
}

/// 🏗️ Builder of the `remove_rule_layout_point` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn remove_rule_layout_point(key: String) -> RewriteRuleMutation {
    crate::standards::v1::subsets::any::schema::mutations::remove_rule_layout_point::remove_rule_layout_point::<RewriteRuleMutation>(key)
}

/// 🏗️ Builder of the `set_rule_layout_points` leaf for this aggregate; the leaf builder stays generic over its aggregate.
pub fn set_rule_layout_points(points: Vec<RuleLayoutPlacement>, cleared: Vec<String>) -> RewriteRuleMutation {
    crate::standards::v1::subsets::any::schema::mutations::set_rule_layout_points::set_rule_layout_points::<RewriteRuleMutation>(points, cleared)
}
//#endregion 🔖️ConcreteBuilders
