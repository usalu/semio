//! 🎛️ Atomic, undoable arrangement of the current layer selection.
#[path="🪡️paths/🦀️.rs"]
pub mod paths;
#[path="🗂️stack/🦀️.rs"]
mod stack;
#[path="🧩️ungroup/🦀️.rs"]
pub mod ungroup;
#[path="🎭️clipping-mask/🦀️.rs"]
pub mod clipping_mask;
#[path="🎯️reach/🦀️.rs"]
pub mod reach;
#[path="🔄️orient/🦀️.rs"]
pub mod orient;
#[path="🎚️panel/🦀️.rs"]
pub mod panel;
#[path="🧵️text-path/🦀️.rs"]
pub mod text_path;
#[path="🔤️text-style/🦀️.rs"]
pub mod text_style;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::transform_section::selected_roots;
use semio_s_artifact_draw_drawing_editor_tool::DrawingSession;
use semio_s_artifact_draw_drawing_model::{drawing_layer_is_locked, find_drawing_layer, find_drawing_layer_location, layer_base, selected_drawing_layers};
#[cfg(test)] use semio_s_artifact_draw_drawing_model::layer_base_mut;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;
use semio_plugin::{ArtifactView, ConfigView, Emit, Fault, NoConfig, NoConfigMutation};

#[derive(Clone, Debug, PartialEq, semio_framework_value::ToValue, semio_framework_value::FromValue, semio_framework_dsl_record_derive::DslRecord, semio_framework_value::RetireOwned)]
#[dsl(keyword = "edit-selection")]
pub struct EditSelection {
    pub operation: String,
    pub ids: Vec<String>,
    /// ⌨️ What was typed, for the operations that take a number, a name or a setting.
    #[value(default)]
    pub value: String,
}

pub fn plan(document: &DrawingSnapshot, ids: &[String], operation: &str,admission:&semio_plugin::AppOperationContext,control:&mut semio_framework_value::NativeEncodeControl<'_>) -> Result<Vec<DrawingMutation>, Fault> {
    plan_named(document, ids, operation, admission, control, " copy")
}

/// 🗣️ [`plan`] ending the name of every named copy with `copy_suffix`, a label of the dispatching locale.
pub fn plan_named(document: &DrawingSnapshot, ids: &[String], operation: &str,admission:&semio_plugin::AppOperationContext,control:&mut semio_framework_value::NativeEncodeControl<'_>,copy_suffix:&str) -> Result<Vec<DrawingMutation>, Fault> {
    plan_measured(document, ids, operation, admission, control, copy_suffix, &Default::default())
}

const ARRANGEMENTS: [&str; 8] = ["alignLeft", "alignCenter", "alignRight", "alignTop", "alignMiddle", "alignBottom", "distributeHorizontal", "distributeVertical"];
const ORIENTATIONS: [&str; 4] = ["flipHorizontal", "flipVertical", "rotateLeft90", "rotateRight90"];

/// 📐️ Whether `operation` moves layers by their bounds, so every text it reaches must be measured first.
pub fn measures(operation: &str) -> bool { ARRANGEMENTS.contains(&operation) || ORIENTATIONS.contains(&operation) || panel::measures(operation) }

/// 📏️ [`plan_named`] placing each text by its exact glyph rectangle from `texts`.
pub fn plan_measured(document: &DrawingSnapshot, ids: &[String], operation: &str,admission:&semio_plugin::AppOperationContext,control:&mut semio_framework_value::NativeEncodeControl<'_>,copy_suffix:&str,texts:&std::collections::BTreeMap<String,[f64;4]>) -> Result<Vec<DrawingMutation>, Fault> {
    if operation=="ungroup" {return ungroup::plan(document,ids).map(|(mutations,_)|mutations);}
    if matches!(operation,"unlockAll"|"showAll") {return plan_release(document,operation,control);}
    let selected = selected_drawing_layers(document, ids);
    if operation=="lock"&&!selected.is_empty() {
        return Ok(selected.iter().filter(|layer|!layer_base(layer).locked).map(|layer|semio_s_artifact_draw_drawing_metadata::set_layer_locked::mutation::set_layer_locked(layer_base(layer).id.clone(),true)).collect());
    }
    if selected.is_empty() { return Err(Fault::from("drawing.selection.layer-required")); }
    if selected.iter().any(|layer| drawing_layer_is_locked(document, &layer_base(layer).id)) { return Err(Fault::from("drawing.layer.unlock-the-selected-layers-before-editing")); }
    if text_path::OPERATIONS.contains(&operation) {return text_path::plan(&selected,operation);}
    if text_style::OPERATIONS.contains(&operation) {return text_style::plan(&selected,operation);}
    if ARRANGEMENTS.contains(&operation) {return plan_arrangement(document,&selected,operation,texts);}
    if ORIENTATIONS.contains(&operation) {return plan_orientation(document,&selected,operation,texts);}
    if operation=="hide" {return Ok(selected.iter().filter(|layer|layer_base(layer).visible).map(|layer|semio_s_artifact_draw_drawing_metadata::set_layer_visible::mutation::set_layer_visible(layer_base(layer).id.clone(),false)).collect());}
    if operation=="releaseClippingMask" {return clipping_mask::release(&selected);}
    if operation=="makeClippingMask"&&clipping_mask::clips_itself(&selected) {let base=layer_base(selected[0]);return Ok(vec![clipping_mask::clip(&base.id,base.attributes.compositing.as_ref())]);}
    if operation=="makeClippingMask"&&selected.len()<2 {return Err(Fault::from("drawing.group.needs-layers"));}
    let locations = selected.iter().map(|layer| find_drawing_layer_location(document, &layer_base(layer).id).ok_or_else(|| Fault::from("drawing.selection.layer-no-longer-exists"))).collect::<Result<Vec<_>, _>>()?;
    let parent = locations[0].parent_id.clone();
    if operation != "toPath" && locations.iter().any(|location| location.parent_id != parent) { return Err(Fault::from("drawing.selection.same-group")); }
    let mut operations = Vec::new();
    match operation {
        "toPath" => {
            for (layer,location) in selected.iter().zip(&locations) {
                if matches!(layer,DrawingLayerNode::Path(_)) { continue; }
                if !matches!(layer,DrawingLayerNode::Shape(_)) { return Err(Fault::from("drawing.path.convert-selection")); }
                let segments=semio_s_artifact_draw_drawing_geometry::layer_to_path_segments(layer);
                if segments.is_empty() || !segments.iter().all(semio_s_artifact_draw_drawing_model::valid_path_segment) { return Err(Fault::from("drawing.path.the-shape-has-no-valid-path-geometry")); }
                let path=DrawingLayerNode::Path(semio_s_artifact_draw_drawing_model::DrawingPathBody { base:layer_base(layer).clone(),segments:segments.into_iter().collect() });
                operations.push(semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(layer_base(layer).id.clone()));
                operations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(location.parent_id.clone(),Some(location.index),path));
            }
        }
        "delete" => operations.extend(selected.iter().map(|layer| semio_s_artifact_draw_drawing_structure::delete_layer::mutation::delete_layer(layer_base(layer).id.clone()))),
        "duplicate" => {
            semio_s_artifact_draw_drawing_io::text::identity::creation::validate_operation(admission).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
            for layer in &selected {
                let mut ordinal = 1usize;
                let identities = loop {
                    control.checkpoint().map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
                    let suffix = format!("{}:{}:{}:{} copy {ordinal}",admission.authoring_seed,admission.app_instance_id,admission.operation_id,admission.generation);
                    let identities=semio_s_artifact_draw_drawing_io::text::identity::clone::admit_clone_identities(layer,&suffix,control).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
                    let mut collision=false;
                    for identity in &identities {
                        control.checkpoint().map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
                        if find_drawing_layer(document,&identity.target).is_some()||operations.iter().any(|operation|matches!(operation,DrawingMutation::DuplicateLayer(previous)if previous.identities.iter().any(|prior|prior.target==identity.target))){collision=true;break;}
                    }
                    if !collision {break identities;}
                    ordinal=ordinal.checked_add(1).ok_or_else(||Fault::new(semio_plugin::FaultOrigin::App, semio_plugin::FaultCode::new("drawing.internal.invariant"), "Drawing duplicate ordinal overflow"))?;
                };
                let mutation=semio_s_artifact_draw_drawing_structure::duplicate_layer::mutation::duplicate_layer(layer_base(layer).id.clone(),identities,if layer_base(layer).name.is_empty() {"".into()} else {copy_suffix.into()});
                operations.push(mutation);
            }
            let repairs=duplicate_text_path_repairs(&selected,&operations,control)?;
            if !repairs.is_empty() {
                let size=operations.len().checked_add(repairs.len()).ok_or_else(||Fault::from("drawing.internal.invariant"))?;
                let mut combined=control.allocate_vec(size).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
                combined.extend(operations);combined.extend(repairs);operations=combined;
            }
        }
        "group" | "makeClippingMask" => {
            semio_s_artifact_draw_drawing_io::text::identity::creation::validate_operation(admission).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
            let mut facts=control.allocate_vec(selected.len()+3).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
            facts.push(control.copy_text(&document.id.to_string_owner()).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?);
            facts.push(control.copy_text(&admission.parent_document_id).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?);
            facts.push(control.copy_text(&admission.authoring_seed).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?);
            for layer in &selected{facts.push(control.copy_text(&layer_base(layer).id.to_string_owner()).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?);}
            let mut parts=control.allocate_vec(facts.len()).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;parts.extend(facts.iter().map(|fact|fact.as_bytes()));
            let identity=semio_s_artifact_draw_drawing_io::text::identity::publication::admit_identity(semio_s_artifact_draw_drawing_model::identity::DrawingIdentityKind::Group,&parts,control).map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
            let group=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(identity,"");
            let group_id = layer_base(&group).id.clone();
            if find_drawing_layer(document, &group_id).is_some() { return Err(Fault::from("drawing.group.exists")); }
            operations.push(semio_s_artifact_draw_drawing_structure::create_layer::mutation::create_layer(parent, Some(locations[0].index), group));
            for (index, layer) in selected.iter().enumerate() { operations.push(semio_s_artifact_draw_drawing_structure::reorder_layer::mutation::reorder_layer(layer_base(layer).id.clone(), Some(group_id.clone()), index)); }
            if operation=="makeClippingMask" { operations.push(clipping_mask::clip(&group_id,None)); }
        }
        "bringToFront" | "sendToBack" | "bringForward" | "sendBackward" => {
            let siblings=match parent.as_ref().and_then(|id|find_drawing_layer(document,id)) {
                Some(DrawingLayerNode::Group(group))=>&group.children,
                _=>&document.layers,
            };
            let order=siblings.iter().map(|layer|layer_base(layer).id.clone()).collect::<Vec<_>>();
            let ids=selected.iter().map(|layer|layer_base(layer).id.clone()).collect::<Vec<_>>();
            let moves=stack::stack_moves(&order,&ids,operation).ok_or_else(||Fault::from("drawing.selection.stack-invalid"))?;
            operations.extend(moves.into_iter().map(|(id,index)|semio_s_artifact_draw_drawing_structure::reorder_layer::mutation::reorder_layer(id.into(),parent.clone(),index)));
        }
        _ => return Err(Fault::from("drawing.operation.unknown-selection-operation")),
    }
    Ok(operations)
}

/// 🧵️ Rebinds copied text to a separately copied guide after every duplicated root exists.
fn duplicate_text_path_repairs(selected:&[&DrawingLayerNode],mutations:&[DrawingMutation],control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<Vec<DrawingMutation>,Fault> {
    if selected.len()<2 {return Ok(Vec::new());}
    fn count_text(node:&DrawingLayerNode,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<usize,Fault> {
        control.checkpoint().map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
        match node {
            DrawingLayerNode::Text(text)=>Ok(usize::from(text.path.is_some())),
            DrawingLayerNode::Group(group)=>{let mut count=0usize;for child in &group.children {count=count.checked_add(count_text(child,control)?).ok_or_else(||Fault::from("drawing.internal.invariant"))?;}Ok(count)},
            _=>Ok(0),
        }
    }
    let mut text_count=0usize;
    for layer in selected {text_count=text_count.checked_add(count_text(layer,control)?).ok_or_else(||Fault::from("drawing.internal.invariant"))?;}
    if text_count==0 {return Ok(Vec::new());}
    type Id=semio_framework_value::paged::PagedUtf8<{usize::MAX}>;
    struct Entry<'a> {source:&'a Id,target:&'a Id,owner:usize,guide:bool}
    let mut total=0usize;
    for mutation in mutations {
        let DrawingMutation::DuplicateLayer(duplicate)=mutation else {return Err(Fault::from("drawing.internal.invariant"));};
        total=total.checked_add(duplicate.identities.len()).ok_or_else(||Fault::from("drawing.internal.invariant"))?;
    }
    let mut entries:Vec<Entry<'_>>=control.allocate_vec(total).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
    for (owner,mutation) in mutations.iter().enumerate() {
        let DrawingMutation::DuplicateLayer(duplicate)=mutation else {unreachable!()};
        for identity in &duplicate.identities {control.checkpoint().map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;entries.push(Entry {source:&identity.source,target:&identity.target,owner,guide:false});}
    }
    entries.sort_unstable_by(|left,right|left.source.cmp(right.source));
    let mut texts=control.allocate_vec(text_count).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
    fn walk<'a>(node:&'a DrawingLayerNode,owner:usize,entries:&mut [Entry<'_>],texts:&mut Vec<(usize,&'a semio_s_artifact_draw_drawing_model::DrawingTextBody)>,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<(),Fault> {
        control.checkpoint().map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
        let index=entries.binary_search_by(|entry|entry.source.cmp(&layer_base(node).id)).map_err(|_|Fault::from("drawing.internal.invariant"))?;
        if matches!(node,DrawingLayerNode::Path(_)|DrawingLayerNode::Shape(_)) {entries[index].guide=true;}
        match node {DrawingLayerNode::Text(text) if text.path.is_some()=>texts.push((owner,text)),DrawingLayerNode::Group(group)=>for child in &group.children {walk(child,owner,entries,texts,control)?;},_=>{}}
        Ok(())
    }
    for (owner,layer) in selected.iter().enumerate() {walk(layer,owner,&mut entries,&mut texts,control)?;}
    let mut repairs=control.allocate_vec(texts.len()).map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
    for (owner,text) in texts {
        control.checkpoint().map_err(semio_s_artifact_draw_drawing_model::drawing_fault)?;
        let Some(path)=text.path.as_ref() else {continue};
        let Ok(guide)=entries.binary_search_by(|entry|entry.source.cmp(&path.layer_id)) else {continue};
        if entries[guide].owner==owner || !entries[guide].guide {continue;}
        let copy=entries.binary_search_by(|entry|entry.source.cmp(&text.base.id)).map_err(|_|Fault::from("drawing.internal.invariant"))?;
        let mut path=path.clone();path.layer_id=(*entries[guide].target).clone();
        repairs.push(semio_s_artifact_draw_drawing_style::replace_text_path::mutation::replace_text_path((*entries[copy].target).clone(),Some(path)));
    }
    Ok(repairs)
}

/// 📋️ The admitted root identities of a batch of duplicate mutations.
pub fn duplicate_selection(mutations:&[DrawingMutation],ids:&[String])->Result<Vec<String>,Fault> {
    let mut copies=std::collections::BTreeMap::new();
    for mutation in mutations {
        let duplicate=match mutation {DrawingMutation::DuplicateLayer(duplicate)=>duplicate,DrawingMutation::ReplaceTextPath(_)=>continue,_=>return Err(Fault::from("drawing.internal.invariant"))};
        let target=duplicate.identities.iter().find(|identity|identity.source==duplicate.layer_id)
            .map(|identity|identity.target.to_string_owner()).ok_or_else(||Fault::from("drawing.internal.invariant"))?;
        copies.insert(duplicate.layer_id.to_string_owner(),target);
    }
    Ok(ids.iter().filter_map(|id|copies.remove(id)).collect())
}

/// 🔓️ Unlocks every locked layer, or shows every hidden one, at any depth.
fn plan_release(document:&DrawingSnapshot,operation:&str,control:&mut semio_framework_value::NativeEncodeControl<'_>)->Result<Vec<DrawingMutation>,Fault> {
    let mut stack=vec![document.layers.iter()];
    let mut mutations=Vec::new();
    while let Some(layers)=stack.last_mut() {
        let Some(layer)=layers.next() else {stack.pop();continue;};
        control.checkpoint().map_err(|error|semio_s_artifact_draw_drawing_model::drawing_fault(error))?;
        let base=layer_base(layer);
        if operation=="unlockAll"&&base.locked {mutations.push(semio_s_artifact_draw_drawing_metadata::set_layer_locked::mutation::set_layer_locked(base.id.clone(),false));}
        if operation=="showAll"&&!base.visible {mutations.push(semio_s_artifact_draw_drawing_metadata::set_layer_visible::mutation::set_layer_visible(base.id.clone(),true));}
        if let DrawingLayerNode::Group(group)=layer {stack.push(group.children.iter());}
    }
    Ok(mutations)
}

/// 🌳️ The outermost selected layers with their ancestor matrix and world bounds; a hidden or locked selection refuses.
fn plan_orientation(document:&DrawingSnapshot,selected:&[&DrawingLayerNode],operation:&str,texts:&std::collections::BTreeMap<String,[f64;4]>)->Result<Vec<DrawingMutation>,Fault> {
    let items=selected_roots(document,selected,texts)?;
    let [left,top,right,bottom]=items.iter().fold([f64::INFINITY,f64::INFINITY,f64::NEG_INFINITY,f64::NEG_INFINITY],|[left,top,right,bottom],(_,_,[x,y,width,height])|[left.min(*x),top.min(*y),right.max(x+width),bottom.max(y+height)]);
    let world=orient::orientation(operation,[left,top,right-left,bottom-top]).filter(|matrix|matrix.iter().all(|value|value.is_finite())).ok_or_else(||Fault::from("drawing.selection.the-selection-has-no-finite-bounds"))?;
    items.into_iter().map(|(layer,parent,_)|{
        let transform=orient::reorient(&layer_base(layer).transform,parent,world).ok_or_else(||Fault::from("drawing.transform.cannot-turn-through-a-singular-or-nonfinite-transform"))?;
        Ok(semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform(layer_base(layer).id.clone(),transform))
    }).collect()
}

fn plan_arrangement(document:&DrawingSnapshot,selected:&[&DrawingLayerNode],operation:&str,texts:&std::collections::BTreeMap<String,[f64;4]>)->Result<Vec<DrawingMutation>,Fault> {
    let items=selected_roots(document,selected,texts)?;
    let bounds=items.iter().map(|(_,_,bounds)|*bounds).collect::<Vec<_>>();
    let deltas=semio_s_artifact_draw_drawing_geometry::arrangement::arrange(&bounds,operation).ok_or_else(||Fault::from(if operation.starts_with("distribute") {"drawing.selection.three-layers-required"}else {"drawing.selection.two-layers-required"}))?;
    let mut mutations=Vec::new();
    for ((layer,parent,_),delta) in items.into_iter().zip(deltas) {
        let source=&layer_base(layer).transform;
        let [x,y,scale_x,scale_y,rotation]=semio_s_artifact_draw_drawing_geometry::translation::translate([source.x,source.y,source.scale_x,source.scale_y,source.rotation],[parent[0],parent[1],parent[2],parent[3],0.0,0.0],delta).ok_or_else(||Fault::from("drawing.transform.cannot-arrange-through-a-singular-or-nonfinite-transform"))?;
        let transform=semio_s_artifact_draw_drawing_model::DrawingTransform {x,y,scale_x,scale_y,rotation,shear:source.shear};
        if transform!=*source {mutations.push(semio_s_artifact_draw_drawing_transform::update_layer_transform::mutation::update_layer_transform(layer_base(layer).id.clone(),transform));}
    }
    Ok(mutations)
}

pub fn handle(payload: &EditSelection, doc: &ArtifactView<'_, DrawingSnapshot>, _cfg: &ConfigView<'_, NoConfig>, session: &mut DrawingSession) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    handle_measured(payload, doc, session, &Default::default())
}

/// 📏️ [`handle`] placing each text by its exact glyph rectangle from `texts`.
pub fn handle_measured(payload: &EditSelection, doc: &ArtifactView<'_, DrawingSnapshot>, session: &mut DrawingSession, texts: &std::collections::BTreeMap<String,[f64;4]>) -> Result<Emit<DrawingMutation, NoConfigMutation>, Fault> {
    let ids = if payload.ids.is_empty() { session.interaction.ids.clone() } else { payload.ids.clone() };
    if panel::handles(&payload.operation) {return panel::apply(payload,&ids,doc.snapshot,session,doc.operation_optional(),texts);}
    if paths::OPERATIONS.contains(&payload.operation.as_str()) {
        let admission=doc.operation()?;
        let points=session.interaction.points.clone();
        let (mutations,selection)=session.with_identity_control(|control|paths::plan(doc.snapshot,&ids,&payload.operation,&points,admission,control))?;
        let mut emit=Emit::mutations(mutations);
        emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&selection,"replace"));
        if !points.is_empty() {emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::point_selection_effect(&[]));}
        return Ok(emit);
    }
    if payload.operation=="ungroup" {
        let (mutations,selection)=ungroup::plan(doc.snapshot,&ids)?;
        let mut emit=Emit::mutations(mutations);
        emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&selection,"replace"));
        return Ok(emit);
    }
    if payload.operation=="invertSelection" {
        let mut emit=Emit::default();
        emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&reach::invert(doc.snapshot,&ids),"replace"));
        return Ok(emit);
    }
    let admission=doc.operation()?;
    let copy_suffix=session.labels.copy_suffix.as_str();
    let mutations=session.with_identity_control(|control|plan_measured(doc.snapshot,&ids,&payload.operation,admission,control,copy_suffix,texts))?;
    let made=match (payload.operation.as_str(),mutations.first()) {("group"|"makeClippingMask",Some(DrawingMutation::CreateLayer(create)))=>Some(vec![semio_s_artifact_draw_drawing_model::layer_base(&create.layer).id.to_string_owner()]),("makeClippingMask"|"releaseClippingMask",_)=>Some(ids.clone()),("duplicate",Some(_))=>Some(duplicate_selection(&mutations,&ids)?),_=>None};
    let mut emit=if mutations.is_empty() { Emit::default() } else { Emit::mutations(mutations) };
    if let Some(made)=made {emit.effects.push(semio_s_artifact_draw_drawing_editor_tool::interaction_select_effect(&made,"replace"));}
    Ok(emit)
}

