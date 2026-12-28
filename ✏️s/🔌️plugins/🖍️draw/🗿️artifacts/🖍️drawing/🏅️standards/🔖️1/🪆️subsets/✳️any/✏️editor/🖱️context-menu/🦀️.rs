//! 🖱️ The drawing editor's context menu on the canvas and the layer tree: the target under the pointer or the shown
//! selection, and the commands eligible for it.

use semio_plugin::{AppActionRegistry, ContextMenuItemSpec, ContextMenuRequest, Menu};
use semio_framework_value::DslValue;
use semio_s_artifact_draw_drawing_editor_interaction::panels::properties::selection_actions::{menu_groups, SelectionActionEligibility};
use semio_s_artifact_draw_drawing_editor_interaction::terminology::{layer_display_name, DrawingPlayLabels};
use semio_s_artifact_draw_drawing_editor_interaction::{DRAWING_INTERACTION_DOMAIN, DRAWING_INTERACTION_GRANULARITY};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::{find_drawing_layer, layer_base, selected_drawing_layers};

/// 🥞️ The arguments that paste a copy in place, directly in front of or behind the selection.
fn paste_stacked_args(order: &str) -> DslValue {
    let DslValue::Object(mut args) = paste_in_place_args() else { return DslValue::Null };
    args.push(("order".to_string(), DslValue::String(order.to_string())));
    DslValue::Object(args)
}

/// 📌️ The arguments that paste a copy exactly where it was copied from.
fn paste_in_place_args() -> DslValue {
    DslValue::object([("anchor".to_string(), DslValue::String("original".to_string())), ("position".to_string(), DslValue::Array(vec![DslValue::float(0.0), DslValue::float(0.0), DslValue::float(0.0)]))])
}

fn operation_label<'a>(labels: &'a DrawingPlayLabels, operation: &str) -> Option<&'a str> {
    Some(match operation {
        "duplicate" => labels.duplicate.as_str(),
        "delete" => labels.delete.as_str(),
        "group" => labels.group.as_str(),
        "ungroup" => labels.ungroup.as_str(),
        "makeClippingMask" => labels.make_clipping_mask.as_str(),
        "releaseClippingMask" => labels.release_clipping_mask.as_str(),
        "toPath" => labels.convert_to_path.as_str(),
        "joinPaths" => labels.join_paths.as_str(),
        "combinePaths" => labels.make_compound.as_str(),
        "releaseCompound" => labels.release_compound.as_str(),
        "attachTextToPath" => labels.attach_text_to_path.as_str(),
        "detachTextFromPath" => labels.detach_text_from_path.as_str(),
        "bringToFront" => labels.bring_front.as_str(),
        "bringForward" => labels.bring_forward.as_str(),
        "sendBackward" => labels.send_backward.as_str(),
        "sendToBack" => labels.send_back.as_str(),
        "flipHorizontal" => labels.flip_horizontal.as_str(),
        "flipVertical" => labels.flip_vertical.as_str(),
        "rotateLeft90" => labels.rotate_left.as_str(),
        "rotateRight90" => labels.rotate_right.as_str(),
        "alignLeft" => labels.align_left.as_str(),
        "alignCenter" => labels.contour_centre.as_str(),
        "alignRight" => labels.align_right.as_str(),
        "alignTop" => labels.align_top.as_str(),
        "alignMiddle" => labels.align_middle.as_str(),
        "alignBottom" => labels.align_bottom.as_str(),
        "distributeHorizontal" => labels.distribute_horizontal.as_str(),
        "distributeVertical" => labels.distribute_vertical.as_str(),
        "lock" => labels.lock.as_str(),
        "hide" => labels.hide.as_str(),
        "invertSelection" => labels.invert_selection.as_str(),
        "unlockAll" => labels.unlock_all.as_str(),
        "showAll" => labels.show_all.as_str(),
        _ => return None,
    })
}

/// 🗼️ The rows that select one of the layers stacked under the pointer, topmost first; none for a single layer.
fn stack_rows(document: &DrawingSnapshot, hits: &[&str], selection: &[String], labels: &DrawingPlayLabels) -> Vec<ContextMenuItemSpec> {
    let layers = hits.iter().filter_map(|id| find_drawing_layer(document, id).map(|layer| (*id, layer))).collect::<Vec<_>>();
    if layers.len() < 2 {
        return Vec::new();
    }
    layers
        .into_iter()
        .map(|(id, layer)| {
            let targets = DslValue::Array(vec![DslValue::object([("granularity".to_string(), DslValue::String(DRAWING_INTERACTION_GRANULARITY.to_string())), ("id".to_string(), DslValue::String(id.to_string()))])]);
            ContextMenuItemSpec {
                id: format!("selectHere.{id}"),
                label: Some(layer_display_name(layer, labels)),
                action: Some("interactionSelect".to_string()),
                args: Some(DslValue::object([
                    ("domainId".to_string(), DslValue::String(DRAWING_INTERACTION_DOMAIN.to_string())),
                    ("targets".to_string(), DslValue::String(semio_framework_pack_json::to_json_string(&targets))),
                    ("merge".to_string(), DslValue::String("replace".to_string())),
                    ("method".to_string(), DslValue::String("pick".to_string())),
                ])),
                checked: selection.iter().any(|selected| selected == id).then_some(true),
                ..Default::default()
            }
        })
        .collect()
}

/// 🧭️ The rows for a right-click or menu key on the canvas or on a layer row. A layer under the pointer that is not
/// part of the selection is the target on its own; otherwise the shown selection is.
/// 🔗️ The group that combines the selected shapes into one boolean shape, one row per operation.
fn combine_row(labels: &DrawingPlayLabels, ids: DslValue) -> ContextMenuItemSpec {
    let children = [("union", &labels.boolean_union), ("difference", &labels.boolean_subtract), ("intersection", &labels.boolean_intersect), ("xor", &labels.boolean_exclude)]
        .map(|(operation, label)| ContextMenuItemSpec {
            id: format!("combine.{operation}"),
            label: Some(label.as_str().to_string()),
            action: Some("combineBoolean".to_string()),
            args: Some(DslValue::object([("operation".to_string(), DslValue::String(operation.to_string())), ("ids".to_string(), ids.clone())])),
            ..Default::default()
        });
    ContextMenuItemSpec { id: "combine".to_string(), label: Some(labels.combine.as_str().to_string()), children: Some(children.into()), ..Default::default() }
}

pub fn rows(request: &ContextMenuRequest, document: &DrawingSnapshot, selection: &[String], labels: &DrawingPlayLabels, view_state: &semio_plugin::ViewModel, registry: &AppActionRegistry) -> Vec<ContextMenuItemSpec> {
    let Some(surface) = request.surface.as_ref().filter(|surface| surface.kind == "canvas2d" || surface.kind == "tree" || surface.hits.iter().any(|hit| hit.domain == "tree")) else { return Vec::new() };
    let hit = surface.hits.iter().map(|hit| &hit.id).find(|id| !selected_drawing_layers(document, std::slice::from_ref(*id)).is_empty());
    if surface.kind != "canvas2d" && hit.is_none() {
        return Vec::new();
    }
    let targets = match hit {
        Some(id) if !selection.contains(id) => vec![id.clone()],
        _ => selection.to_vec(),
    };
    let selected = selected_drawing_layers(document, &targets);
    let ids = selected.iter().map(|layer| layer_base(layer).id.clone()).collect::<Vec<_>>();
    let eligibility = SelectionActionEligibility::from_selection(document, &selected, &targets);
    let mut menu = Menu::of(registry, view_state);
    for (group, operations) in menu_groups(&eligibility, targets == selection).iter().enumerate() {
        if group > 0 {
            menu = menu.separator();
        }
        for operation in operations {
            menu = match *operation {
                "copy" => menu.command("copy"),
                "cut" => menu.command("cut"),
                "paste" => menu.command("paste"),
                "pasteInPlace" => menu.item(ContextMenuItemSpec { id: "pasteInPlace".to_string(), label: Some(labels.paste_in_place.as_str().to_string()), action: Some("paste".to_string()), args: Some(paste_in_place_args()), ..Default::default() }),
                "pasteInFront" | "pasteBehind" => {
                    let (label, order) = if *operation == "pasteInFront" { (&labels.paste_in_front, "front") } else { (&labels.paste_behind, "behind") };
                    menu.item(ContextMenuItemSpec { id: operation.to_string(), label: Some(label.as_str().to_string()), action: Some("paste".to_string()), args: Some(paste_stacked_args(order)), ..Default::default() })
                }
                "copyAsSvg" | "copyAsPng" => {
                    let (label, format) = if *operation == "copyAsSvg" { (&labels.copy_as_svg, "svg") } else { (&labels.copy_as_png, "png") };
                    menu.item(ContextMenuItemSpec { id: operation.to_string(), label: Some(label.as_str().to_string()), action: Some("exportDocument".to_string()), args: Some(DslValue::object([("format".to_string(), DslValue::String(format.to_string())), ("clipboard".to_string(), DslValue::Bool(true))])), ..Default::default() })
                }
                "replaceImage" => menu.item(ContextMenuItemSpec { id: "replaceImage".to_string(), label: Some(labels.replace_image.as_str().to_string()), action: Some("importImage".to_string()), args: Some(DslValue::object([("replaceId".to_string(), DslValue::String(targets[0].to_string()))])), ..Default::default() }),
                operation => match operation_label(labels, operation) {
                    Some(label) => menu.item(ContextMenuItemSpec {
                        id: operation.to_string(),
                        label: Some(label.to_string()),
                        action: Some("editSelection".to_string()),
                        args: Some(DslValue::object([("operation".to_string(), DslValue::String(operation.to_string())), ("ids".to_string(), DslValue::Array(ids.iter().map(|id| DslValue::String(id.to_string_owner())).collect()))])),
                        destructive: (operation == "delete").then_some(true),
                        ..Default::default()
                    }),
                    None => menu,
                },
            };
        }
    }
    let hits = if surface.kind == "canvas2d" { surface.hits.iter().map(|hit| hit.id.as_str()).collect() } else { Vec::new() };
    let stacked = stack_rows(document, &hits, selection, labels);
    let mut rows = menu.build();
    if eligibility.allows("combineBoolean") {
        rows.push(combine_row(labels, DslValue::Array(ids.iter().map(|id| DslValue::String(id.to_string_owner())).collect())));
    }
    if !stacked.is_empty() {
        rows.push(ContextMenuItemSpec { id: "selectHere".to_string(), label: Some(labels.select_here.as_str().to_string()), children: Some(stacked), ..Default::default() });
    }
    rows
}
