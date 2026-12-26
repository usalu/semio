//! 🧱️ CAD play app commands — object lifecycle: create, patch (single and multi-selection), delete, duplicate.
//!
//! 🪆️ Object data lives inside the pane's composed `s.stdio.semio@v1/model` CHILD document and is edited only there
//! (design §20.15 of ticket 26/09/30/NON-DESTRUCTIVE-HISTORY-EDITING): each handler reads the panes' composed models
//! through the child view, decides its child-lane leaves (`insert-element`, `remove-element`, `set-element`, the relative
//! `drag-elements`) and publishes them on the child that holds the object. The parent document never changes, the pane's
//! child id stays stable, and every leaf is its own editable history row.

use semio_s_artifact_cad_cad_config::{CadConfig, CadConfigMutation};
use semio_s_artifact_cad_cad_transform::{cad_child_leaves_emit, cad_pane_models, CadPaneModels, cad_transform_tool_emit, CadToolEntry, CadTransformRecord};
use semio_s_artifact_cad_cad_inferences::next_cad_id;
use semio_s_artifact_cad_cad_kit::CadDispatchCtx;
use semio_s_artifact_cad_cad_interaction::{parameters, reshape_parameter};
use semio_s_artifact_cad_cad_kit::{axis3_index, cad_commit_scene, entry_number, entry_unchanged, euler_degrees, CAD_MIXED, element_shape, replacement_entries, create_object_entry, delete_object_leaves, duplicate_object_entries, cad_element_node, cad_element_set_node, cad_whole_groups, cad_live_ids, cad_targets, ids_or_selection, make_object_for_typology, patch_objects_leaves};
use semio_s_artifact_cad_cad_modes::windows::config::cad_pane_from_view;
use semio_s_artifact_cad_cad_mutations::CadMutation;
use semio_s_artifact_cad_cad_mut_nodes::{create_node::CreateNode, delete_node::DeleteNode};
use semio_s_artifact_cad_cad_model::snapshot::CadNode;
use semio_s_artifact_cad_cad_model::{geometry::cad_object_from_model_element, snapshot::CadPaneId, snapshot::CadSnapshot};
use semio_s_artifact_cad_cad_kit::editor::cad::terminology::object_name;
use semio_s_artifact_cad_cad_model::geometry::CadObject;
use semio_ui_locale::{Locale, Terminology};
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, FaultCode, FaultOrigin};
use semio_framework_value_derive::{FromValue, ToValue};

/// 📣️ A refusal the viewer is told in their language by the notice of `code`.
fn refusal(code: &'static str, message: &'static str) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message)
}

fn object_targets(object_id: &str, selection: &[String]) -> Vec<String> {
    if object_id.is_empty() { selection.to_vec() } else { vec![object_id.to_string()] }
}

#[cfg(test)]
mod target_tests {
    use super::object_targets;

    #[test]
    fn explicit_object_takes_precedence_over_the_selection() {
        let selection = vec!["first".into(), "second".into()];
        assert_eq!(object_targets("", &selection), selection);
        assert_eq!(object_targets("explicit", &selection), vec!["explicit"]);
        assert!(object_targets("", &[]).is_empty());
    }
}

/// 🪟️ The pane a document-mutating object gesture lands in: the addressed window instance when the
/// host supplied one, otherwise the shape pane (the layout's first quadrant).
fn target_pane(ctx: &CadDispatchCtx) -> CadPaneId {
    ctx.view_state.as_ref().and_then(|view| cad_pane_from_view(view).ok()).unwrap_or(CadPaneId::Shape)
}

/// 🧭️ An inspector origin DELTA (`origin.x` … with `delta`, no absolute `value`) is a drag of the addressed objects along
/// that axis — the transform tool's relative `drag-elements`, never an absolute placement; `None` for every other edit.
fn origin_delta_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, ids: Vec<String>, field: &str, value: Option<&String>, delta: Option<f64>) -> Option<Emit<CadMutation, CadConfigMutation>> {
    let (None, Some(delta), Some(axis)) = (value, delta, axis3_index(field, "origin")) else { return None };
    let mut offset = [0.0; 3];
    offset[axis] = delta;
    Some(cad_transform_tool_emit(doc, verb, vec![CadToolEntry::Transform(CadTransformRecord::drag(ids, offset))]))
}

/// 🎯️ The plain child edit that applies `field`'s absolute or per-object edit across `ids`: one `set-element` per object
/// that changes, on the pane child holding it.
fn patch_emit(doc: &ArtifactView<'_, CadSnapshot>, ids: &[String], field: &str, value: Option<&String>, delta: Option<f64>) -> Emit<CadMutation, CadConfigMutation> {
    let models = cad_pane_models(doc.snapshot, &doc.children);
    let value = value.map(|value| semio_s_artifact_cad_cad_kit::command_value_json(field, value));
    let delta = delta.map(semio_framework_value::DslValue::float);
    let leaves = patch_objects_leaves(&models, ids, field, value.as_ref(), delta.as_ref());
    cad_child_leaves_emit(&models, None, leaves)
}

/// 🏷️ Whether `entered` is how `object` is already named to some viewer: the row commits what it shows, and a generated
/// name handed back unchanged must not become typed text.
fn named(object: &CadObject, entered: &str) -> bool {
    [Terminology::Native, Terminology::Reuse].into_iter().any(|terminology| [Locale::En, Locale::De].into_iter().any(|locale| object_name(object, Some((terminology, locale))) == entered))
}

/// 🔒️ Whether `field` changes where or what an object is, which a locked object refuses.
fn reshapes(field: &str) -> bool {
    field == "label" || ["origin.", "rotation.", "scale.", "orientation.", "shape."].iter().any(|prefix| field.starts_with(prefix))
}

fn refused(code: &str, message: impl Into<String>) -> Fault {
    Fault::new(FaultOrigin::App, FaultCode::new(code), message.into())
}

/// 🎛️ One inspection panel edit across `ids`: a locked object refuses it, a number is read with either decimal mark and
/// leaves every object alone that already shows it, and the rows of a mixed selection nothing was chosen for change
/// nothing. `None` for every field that needs none of that.
fn entry_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, ids: &[String], field: &str, value: Option<&String>) -> Option<Result<Emit<CadMutation, CadConfigMutation>, Fault>> {
    let entered = value?;
    let nothing = || Some(Ok(Emit::default()));
    if entered == CAD_MIXED {
        return nothing();
    }
    if !reshapes(field) {
        return None;
    }
    let models = cad_pane_models(doc.snapshot, &doc.children);
    if models.0.iter().flat_map(|(_, _, model)| model.elements.iter()).any(|element| ids.contains(&element.id) && cad_object_from_model_element(element).locked) {
        return Some(Err(refused("cad.object.locked", "locked")));
    }
    if field == "label" {
        let renamed: Vec<String> = models.0.iter().flat_map(|(_, _, model)| model.elements.iter()).filter(|element| ids.contains(&element.id) && !named(&cad_object_from_model_element(element), entered)).map(|element| element.id.clone()).collect();
        if entered.trim().is_empty() || renamed.is_empty() {
            return nothing();
        }
        let leaves = patch_objects_leaves(&models, &renamed, field, Some(&semio_framework_value::DslValue::String(entered.clone())), None);
        return Some(Ok(cad_child_leaves_emit(&models, None, leaves)));
    }
    if entered.trim().is_empty() {
        return nothing();
    }
    let Some(number) = entry_number(entered) else { return Some(Err(refused("cad.object.not-a-number", entered.clone()))) };
    if field.starts_with("scale.") && number <= 0.0 {
        return Some(Err(refused("cad.shape.positive-factor", "positive-factor")));
    }
    if let Some(key) = field.strip_prefix("shape.") {
        return Some(shape_emit(doc, verb, &models, ids, key, number));
    }
    let (base, decimals) = match field.split_once('.') {
        Some(("rotation", _)) => ("rotation", 2),
        Some((base, _)) => (base, 3),
        None => return None,
    };
    let axis = axis3_index(field, base)?;
    let changed: Vec<String> = models
        .0
        .iter()
        .flat_map(|(_, _, model)| model.elements.iter())
        .filter(|element| ids.contains(&element.id))
        .filter(|element| {
            let object = cad_object_from_model_element(element);
            let held = match base {
                "origin" => object.origin[axis],
                "scale" => object.scale.unwrap_or([1.0; 3])[axis],
                _ => euler_degrees(object.orientation.unwrap_or([0.0, 0.0, 0.0, 1.0]))[axis],
            };
            !entry_unchanged(held, number, decimals)
        })
        .map(|element| element.id.clone())
        .collect();
    let leaves = patch_objects_leaves(&models, &changed, field, Some(&semio_framework_value::DslValue::float(number)), None);
    Some(Ok(cad_child_leaves_emit(&models, None, leaves)))
}

/// 🎛️ A `shape.<parameter>` edit: each addressed object that has the parameter is rebuilt under its own id, all as one
/// history step; a value its tool refuses changes nothing and says why.
fn shape_emit(doc: &ArtifactView<'_, CadSnapshot>, verb: &str, models: &CadPaneModels, ids: &[String], key: &str, value: f64) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
    let mut entries = Vec::new();
    for (pane, _, model) in &models.0 {
        let scene = cad_commit_scene(doc.snapshot, &doc.children, *pane);
        for element in model.elements.iter().filter(|element| ids.contains(&element.id)) {
            let Some(object) = scene.object(&element.id) else { continue };
            let shape = element_shape(element);
            let computed = object.solid_handle.as_ref().is_some_and(|handle| scene.geometry.as_ref().is_some_and(|geometry| geometry.owned_breps.contains_key(handle)));
            if !parameters(object, shape.as_deref(), computed).iter().any(|(name, held)| *name == key && !entry_unchanged(*held, value, 3)) {
                continue;
            }
            let replacement = reshape_parameter(object, shape.as_deref(), computed, (key, value), &|prefix: &str| next_cad_id(prefix)).map_err(|refusal| refused(&format!("cad.shape.{}", refusal.reason.code()), refusal.key()))?;
            entries.extend(replacement_entries(models, *pane, &replacement));
        }
    }
    Ok(if entries.is_empty() { Emit::default() } else { cad_transform_tool_emit(doc, verb, entries) })
}

//#region 🔖️AddObject
pub mod add_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "add-object")]
    pub struct AddObject {
        pub typology: Option<String>,
    }

    pub fn handle(payload: &AddObject, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let pane = target_pane(ctx);
        let typology = payload.typology.clone().unwrap_or_else(|| "spatial.shape.primitive.box".to_string());
        let models = cad_pane_models(doc.snapshot, &doc.children);
        let Some(model) = models.model(pane) else {
            return Err(Fault::new(FaultOrigin::App, FaultCode::new("cad.object.pane-uncomposed"), format!("addObject cannot land in the {} pane: it composes no model child", pane.model_definition_id())).with_param("pane", pane.model_definition_id()));
        };
        let object = make_object_for_typology(&typology, model.elements.len(), pane);
        Ok(cad_transform_tool_emit(doc, "addObject", vec![create_object_entry(pane, &object)]))
    }
}
//#endregion 🔖️AddObject

//#region 🔖️PatchObject
pub mod patch_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-object")]
    pub struct PatchObject {
        pub object_id: String,
        pub field: String,
        pub value: Option<String>,
        pub delta: Option<f64>,
    }

    pub fn handle(payload: &PatchObject, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, _ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        if payload.object_id.is_empty() {
            return Ok(Emit::default());
        }
        if let Some(emit) = origin_delta_emit(doc, "patchObject", vec![payload.object_id.clone()], &payload.field, payload.value.as_ref(), payload.delta) {
            return Ok(emit);
        }
        if let Some(emit) = entry_emit(doc, "patchObject", std::slice::from_ref(&payload.object_id), &payload.field, payload.value.as_ref()) {
            return emit;
        }
        Ok(patch_emit(doc, std::slice::from_ref(&payload.object_id), &payload.field, payload.value.as_ref(), payload.delta))
    }
}
//#endregion 🔖️PatchObject

//#region 🔖️PatchSelection
pub mod patch_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "patch-selection")]
    pub struct PatchSelection {
        pub object_ids: Vec<String>,
        pub field: String,
        pub value: Option<String>,
        pub delta: Option<f64>,
    }

    pub fn handle(payload: &PatchSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let ids = cad_targets(&cad_pane_models(doc.snapshot, &doc.children), &payload.object_ids, &ctx.interaction.ids)?;
        if let Some(emit) = origin_delta_emit(doc, "patchSelection", ids.clone(), &payload.field, payload.value.as_ref(), payload.delta) {
            return Ok(emit);
        }
        if let Some(emit) = entry_emit(doc, "patchSelection", &ids, &payload.field, payload.value.as_ref()) {
            return emit;
        }
        Ok(patch_emit(doc, &ids, &payload.field, payload.value.as_ref(), payload.delta))
    }
}
//#endregion 🔖️PatchSelection

//#region 🔖️DeleteObject
pub mod delete_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "delete-object")]
    pub struct DeleteObject {
        pub object_id: String,
    }

    /// 🚮️ Removes the named object, or every selected one; with no object selected the delete verb (and its keys) removes the selected
    /// dimension or note.
    pub fn handle(payload: &DeleteObject, doc: &ArtifactView<'_, CadSnapshot>, cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let models = cad_pane_models(doc.snapshot, &doc.children);
        let named = object_targets(&payload.object_id, &ctx.interaction.ids);
        let targets = cad_live_ids(&models, &named).unwrap_or(named);
        if targets.is_empty() && payload.object_id.is_empty() {
            let emit = crate::annotation::delete_annotation::handle(&crate::annotation::delete_annotation::DeleteAnnotation { annotation_id: String::new() }, doc, cfg, ctx)?;
            if emit.artifact_mutations.is_empty() {
                return Err(refusal("cad.edit.nothing-selected", "no object, dimension or note is selected"));
            }
            return Ok(emit);
        }
        if targets.is_empty() {
            return Err(refusal("cad.edit.nothing-selected", "no object is named or selected"));
        }
        let leaves: Vec<_> = targets.iter().flat_map(|id| delete_object_leaves(&models, id)).collect();
        if leaves.is_empty() && targets.iter().any(|id| models.pane_of(id).is_some()) {
            return Err(refusal("cad.object.locked", "every object to delete is locked"));
        }
        Ok(cad_child_leaves_emit(&models, None, leaves))
    }
}
//#endregion 🔖️DeleteObject

//#region 🔖️Group
/// 🗂️ The node each of `ids` hangs on, in the order met, each node once.
fn nodes_of(models: &CadPaneModels, ids: &[String]) -> Vec<String> {
    let mut nodes = Vec::new();
    for element in models.0.iter().flat_map(|(_, _, model)| &model.elements).filter(|element| ids.contains(&element.id)) {
        if let Some(node) = cad_object_from_model_element(element).styling.node {
            if !nodes.contains(&node) {
                nodes.push(node);
            }
        }
    }
    nodes
}

pub mod group_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "group-selection")]
    pub struct GroupSelection {
        pub object_ids: Vec<String>,
    }

    /// 🫂️ One new node of the model tree holding the named or selected objects, as one step.
    pub fn handle(payload: &GroupSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let ids = cad_targets(&cad_pane_models(doc.snapshot, &doc.children), &payload.object_ids, &ctx.interaction.ids)?;
        let id = next_cad_id("node");
        let mut emit = patch_emit(doc, &ids, "node", Some(&id), None);
        if emit.child_preparations.is_empty() {
            return Err(refusal("cad.edit.nothing-selected", "no object is named or selected"));
        }
        emit.artifact_mutations.push(CadMutation::CreateNode(CreateNode { node: CadNode { id, label: String::new(), kind: "group".into() }, index: None }));
        Ok(emit)
    }
}

pub mod ungroup_selection {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "ungroup-selection")]
    pub struct UngroupSelection {
        pub object_ids: Vec<String>,
    }

    /// 🔓️ Dissolves every node the named or selected objects hang on: all their members leave it and the node goes, as one step.
    pub fn handle(payload: &UngroupSelection, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let models = cad_pane_models(doc.snapshot, &doc.children);
        let nodes = nodes_of(&models, &ids_or_selection(&payload.object_ids, &ctx.interaction.ids));
        if nodes.is_empty() {
            return Err(refusal("cad.group.not-grouped", "no selected object belongs to a group"));
        }
        let members: Vec<String> = models.0.iter().flat_map(|(_, _, model)| &model.elements).filter(|element| cad_object_from_model_element(element).styling.node.is_some_and(|node| nodes.contains(&node))).map(|element| element.id.clone()).collect();
        let mut emit = patch_emit(doc, &members, "node", Some(&"none".to_string()), None);
        emit.artifact_mutations.extend(nodes.into_iter().filter(|node| doc.snapshot.nodes.iter().any(|held| &held.id == node)).map(|node_id| CadMutation::DeleteNode(DeleteNode { node_id })));
        Ok(emit)
    }
}
//#endregion 🔖️Group

//#region 🔖️DuplicateObject
pub mod duplicate_object {
    use super::*;

    #[derive(Clone, Debug, PartialEq, ToValue, FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
    #[dsl(keyword = "duplicate-object")]
    pub struct DuplicateObject {
        pub object_id: String,
    }

    pub fn handle(payload: &DuplicateObject, doc: &ArtifactView<'_, CadSnapshot>, _cfg: &ConfigView<'_, CadConfig>, ctx: &mut CadDispatchCtx) -> Result<Emit<CadMutation, CadConfigMutation>, Fault> {
        let models = cad_pane_models(doc.snapshot, &doc.children);
        let targets = cad_targets(&models, &object_targets(&payload.object_id, &[]), &ctx.interaction.ids)?;
        let groups: Vec<(String, CadNode)> = cad_whole_groups(&doc.snapshot.nodes, &models, &targets).into_iter().map(|node| (node.id.clone(), CadNode { id: next_cad_id("node"), ..node })).collect();
        let mut entries: Vec<CadToolEntry> = targets.iter().flat_map(|id| duplicate_object_entries(&models, id)).collect();
        for entry in &mut entries {
            if let CadToolEntry::Create { element, .. } = entry {
                if let Some((_, group)) = cad_element_node(element).and_then(|node| groups.iter().find(|(held, _)| *held == node)) {
                    cad_element_set_node(element, Some(&group.id));
                }
            }
        }
        let mut emit = cad_transform_tool_emit(doc, "duplicateObject", entries);
        if !emit.child_preparations.is_empty() {
            emit.artifact_mutations.extend(groups.into_iter().map(|(_, node)| CadMutation::CreateNode(CreateNode { node, index: None })));
        }
        Ok(emit)
    }
}
//#endregion 🔖️DuplicateObject
