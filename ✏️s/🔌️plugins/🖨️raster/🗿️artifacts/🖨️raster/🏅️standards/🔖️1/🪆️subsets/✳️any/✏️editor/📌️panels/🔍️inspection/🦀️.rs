//! 🔍️ Localized selection properties and foreground controls through semantic commands, and the image panel of the
//! document-wide settings, which no layer selection hides.
use crate::config::RasterConfig;
use crate::terminology::RasterPlayLabels;
use crate::{raster_action, ui_label, ui_value_list, ui_value_map, ui_value_text};
use semio_s_artifact_raster_raster_model::{find_layer, layer_name, layer_node_id, layer_opacity, layer_blend_mode, layer_transform, layer_visible, layer_locked, layer_protection, require_layer_edit};
use semio_s_artifact_raster_raster_model::{RasterBlendMode, RasterLayerNode};
use semio_s_artifact_raster_raster_model::snapshot::RasterSnapshot as RasterDocument;
use semio_plugin::plugin_app_close_prelude::{InputKind, Trigger};
use semio_plugin::{Buildable, HasBase, HasChildren};
use semio_plugin::activation_target;
use semio_plugin::BuiltNode;
use semio_ui_locale::LabelText;
use semio_ui_locale::LocalizedLabel;
use semio_plugin::PanelGroup;
use semio_plugin::PanelTabDefinition;
use semio_plugin::PanelTabKind;
use semio_plugin::PanelTreeBuilder;
use semio_plugin::PluginAssemblyError;
use semio_plugin::UiAssemblyResult;
use semio_plugin::UiText;
use semio_plugin::FRAMEWORK_PANEL_TAB_INSPECTION_ID;
use semio_ui_contract as ui;

pub const RASTER_PLAY_BODY_PROPERTIES: &str = "raster.play.properties";
const ROOT: &str = "raster-inspector";
const MOVE_INTO_ROWS: usize = 16;

#[path = "🎨️colors/🦀️.rs"]
mod colors;
#[path = "🌈️operations/🦀️.rs"]
mod operations;
#[path = "🧭️view-aids/🦀️.rs"]
mod view_aids;
#[path = "🎛️parameters/🦀️.rs"]
mod parameters;
#[path = "📐️size/🦀️.rs"]
mod size;
#[path = "🔤️content/🦀️.rs"]
mod content;
#[path = "🖊️stroke/🦀️.rs"]
mod stroke;

pub fn definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(FRAMEWORK_PANEL_TAB_INSPECTION_ID.into()), label: LocalizedLabel::native("Inspection", "Inspektion"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_PROPERTIES.into()), children: Vec::new() }
}

pub const RASTER_PLAY_BODY_ARRANGE: &str = "raster.play.arrange";
pub const RASTER_PLAY_ARRANGE_TAB_ID: &str = "raster.panel.arrange";

/// 📐️ The tab of the placement, the mask and the layer actions of the selection.
pub fn arrange_definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_ARRANGE_TAB_ID.into()), label: LocalizedLabel::native("Arrange", "Anordnen"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_ARRANGE.into()), children: Vec::new() }
}

pub const RASTER_PLAY_BODY_SELECTION: &str = "raster.play.selection";
pub const RASTER_PLAY_SELECTION_TAB_ID: &str = "raster.panel.selection";

/// 🪄️ The tab of the pixel selection and the strokes drawn along it.
pub fn selection_definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_SELECTION_TAB_ID.into()), label: LocalizedLabel::native("Selection", "Auswahl"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_SELECTION.into()), children: Vec::new() }
}

pub const RASTER_PLAY_BODY_FILTER: &str = "raster.play.filter";
pub const RASTER_PLAY_FILTER_TAB_ID: &str = "raster.panel.filter";

/// 🎛️ The tab of the filters and pixel operations of the selected pixel layer.
pub fn filter_definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_FILTER_TAB_ID.into()), label: LocalizedLabel::native("Filters", "Filter"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_FILTER.into()), children: Vec::new() }
}

pub const RASTER_PLAY_BODY_COLORS: &str = "raster.play.colors";
pub const RASTER_PLAY_COLORS_TAB_ID: &str = "raster.panel.colors";

/// 🎨️ The tab of the foreground, background and swatch colours.
pub fn colors_definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_COLORS_TAB_ID.into()), label: LocalizedLabel::native("Colors", "Farben"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_COLORS.into()), children: Vec::new() }
}

fn capacity() -> PluginAssemblyError { PluginAssemblyError::new("raster.inspector.capacity", "Raster inspection exceeds its UI capacity") }
fn text(value: &str) -> UiAssemblyResult<UiText> { UiText::try_from_str(value).ok_or_else(capacity) }

fn value(layer: &RasterLayerNode, field: &str, document: &RasterDocument) -> String {
    match field {
        "name" => layer_name(layer).into(),
        "visible" => layer_visible(layer).to_string(),
        "locked" => layer_locked(layer).to_string(),
        "clipping" => { let (RasterLayerNode::Pixel { clipping, .. } | RasterLayerNode::Group { clipping, .. } | RasterLayerNode::Adjustment { clipping, .. }) = layer; clipping.to_string() }
        "alphaLocked" => matches!(layer, RasterLayerNode::Pixel { alpha_locked: true, .. }).to_string(),
        "opacity" => layer_opacity(layer).to_string(),
        "blendMode" => layer_blend_mode(layer).name().into(),
        "transformScaleX"|"transformScaleY"|"transformRotation"|"transformShearX"=>{
            let Ok(controls)=semio_framework_pixels::compositing::frames::decompose(layer_transform(layer).as_affine()) else {return String::new();};
            match field {"transformScaleX"=>controls.scale_x,"transformScaleY"=>controls.scale_y,"transformRotation"=>controls.rotation,_=>controls.shear_x}.to_string()
        }
        "transformSkewY" => "0".into(),
        "transformX" => layer_transform(layer).x.to_string(),
        "transformY" => layer_transform(layer).y.to_string(),
        "width" => if let RasterLayerNode::Pixel { width, .. } = layer { width.unwrap_or(512).to_string() } else { String::new() },
        "maskPresent" | "maskEnabled" | "maskInvert" | "maskLinked" => {
            let (RasterLayerNode::Pixel { mask, .. } | RasterLayerNode::Group { mask, .. }) = layer else { return String::new(); };
            match field {
                "maskPresent" => mask.is_some(),
                "maskEnabled" => mask.as_ref().is_some_and(|mask| mask.enabled),
                "maskLinked" => mask.as_ref().is_some_and(|mask| mask.linked),
                _ => mask.as_ref().is_some_and(|mask| mask.invert),
            }.to_string()
        }
        "maskX" | "maskY" | "maskScaleX" | "maskScaleY" | "maskRotation" | "maskShearX" | "maskWidth" | "maskHeight" => {
            let (RasterLayerNode::Pixel { mask: Some(mask), .. } | RasterLayerNode::Group { mask: Some(mask), .. }) = layer else { return String::new(); };
            let image = mask.image_key.as_ref().and_then(|key| document.assets.get(key)).and_then(|asset| asset.local_owner::<semio_s_artifact_stdio_semio_image::schema::snapshot::SemioImageSnapshot>());
            match field {
                "maskX" => mask.transform.x.to_string(),
                "maskY" => mask.transform.y.to_string(),
                "maskScaleX" | "maskScaleY" | "maskRotation" | "maskShearX" => {
                    let Ok(controls)=semio_framework_pixels::compositing::frames::decompose(mask.transform.as_affine()) else {return String::new();};
                    match field {"maskScaleX"=>controls.scale_x,"maskScaleY"=>controls.scale_y,"maskRotation"=>controls.rotation,_=>controls.shear_x}.to_string()
                },
                "maskWidth" => mask.width.or_else(|| image.map(|image| image.width)).unwrap_or(512).to_string(),
                _ => mask.height.or_else(|| image.map(|image| image.height)).unwrap_or(512).to_string(),
            }
        }
        "height" => if let RasterLayerNode::Pixel { height, .. } = layer { height.unwrap_or(512).to_string() } else { String::new() },
        _ => String::new(),
    }
}

fn field_row(field: &str, label: LabelText, selected: &[&RasterLayerNode], labels: &RasterPlayLabels, document: &RasterDocument) -> UiAssemblyResult<BuiltNode> {
    let initial = value(selected[0], field, document);
    let mixed = selected.iter().skip(1).any(|layer| value(layer, field, document) != initial);
    let args = ui_value_map([("field", ui_value_text(field)?), ("layerIds", ui_value_list(selected.iter().map(|layer| ui_value_text(layer_node_id(layer))).collect::<UiAssemblyResult<Vec<_>>>()?)?)])?;
    let (action, args) = raster_action("patchLayers", Some(args))?;
    let args = args.ok_or_else(capacity)?;
    let id = format!("{ROOT}.{field}.input");
    let mut control = if matches!(field, "locked" | "visible" | "clipping" | "alphaLocked" | "maskPresent" | "maskEnabled" | "maskInvert" | "maskLinked") {
        ui::toggle(initial == "true").try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?
    } else if field == "blendMode" {
        let mut input = ui::select(text(if mixed { "" } else { &initial })?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?;
        for mode in RasterBlendMode::ALL {
            let name = match mode {RasterBlendMode::Normal=>labels.blend_normal,RasterBlendMode::Multiply=>labels.blend_multiply,RasterBlendMode::Screen=>labels.blend_screen,RasterBlendMode::Overlay=>labels.blend_overlay,RasterBlendMode::Darken=>labels.blend_darken,RasterBlendMode::Lighten=>labels.blend_lighten,RasterBlendMode::ColorDodge=>labels.blend_color_dodge,RasterBlendMode::ColorBurn=>labels.blend_color_burn,RasterBlendMode::HardLight=>labels.blend_hard_light,RasterBlendMode::SoftLight=>labels.blend_soft_light,RasterBlendMode::Difference=>labels.blend_difference,RasterBlendMode::Exclusion=>labels.blend_exclusion,RasterBlendMode::Hue=>labels.blend_hue,RasterBlendMode::Saturation=>labels.blend_saturation,RasterBlendMode::Color=>labels.blend_color,RasterBlendMode::Luminosity=>labels.blend_luminosity};
            input = input.try_item(text(mode.name())?, ui_label(name.as_str())?).map_err(|_| capacity())?;
        }
        input.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?
    } else {
        let kind = if field == "name" { InputKind::Text } else { InputKind::Number };
        let mut input = ui::input(kind).value(text(if mixed { "" } else { &initial })?).try_id(&id).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.commit(text("blur")?);
        if mixed { input = input.placeholder(ui_label(labels.mixed.as_str())?); }
        if field == "opacity" { input = input.min(0.0).max(1.0).step(0.01); }
        if matches!(field, "width" | "height" | "maskWidth" | "maskHeight") { input = input.min(1.0).max(16384.0).step(1.0); }
        if matches!(field, "maskScaleX" | "maskScaleY" | "maskShearX" | "transformScaleX" | "transformScaleY" | "transformShearX") { input = input.step(0.01); }
        if field == "transformSkewY" { input = input.min(-88.0).max(88.0).step(1.0); }
        input.try_on_with(Trigger::Commit, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?
    };
    control.disabled=selected.iter().any(|layer|layer_protection(&document.layers,layer_node_id(layer)).is_none_or(|policy|match field {
        "visible"=>false,
        "locked"=>!policy.can_change_lock,
        "transformX"|"transformY"|"transformScaleX"|"transformScaleY"|"transformRotation"|"transformShearX"|"transformSkewY"|"width"|"height"=>!policy.structural,
        _=>!policy.editable,
    }));
    let disabled=control.disabled;
    let mut row=ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{field}")).map_err(|_| capacity())?.try_child(control).map_err(|_| capacity())?;
    if disabled {row=row.description(text(labels.locked_hint.as_str())?);}
    row.try_build().map_err(|_|capacity())
}

/// 🧮️ The records a built row charges the panel document: itself and everything below it.
fn node_count(node: &BuiltNode) -> usize {
    1 + node.children.iter().map(node_count).sum::<usize>()
}

/// 🪆️ The groups the selection can be moved into, top of the stack first: never a selected group, its contents or the group that already holds all of it.
fn enterable_groups<'a>(layers: &'a [RasterLayerNode], chosen: &[&RasterLayerNode], found: &mut Vec<&'a RasterLayerNode>) {
    for layer in layers.iter().rev() {
        let RasterLayerNode::Group { children, .. } = layer else { continue };
        if chosen.iter().any(|root| layer_node_id(root) == layer_node_id(layer)) { continue; }
        if !chosen.iter().all(|root| children.iter().any(|child| layer_node_id(child) == layer_node_id(root))) { found.push(layer); }
        enterable_groups(children, chosen, found);
    }
}

/// 🎛️ The kind picker of the selected adjustment layers and, when they share one kind, its parameter editor with the
/// histogram of the pixels below.
fn adjustment_rows(document: &RasterDocument, selected: &[&RasterLayerNode], labels: &RasterPlayLabels, rows: &mut Vec<BuiltNode>) -> UiAssemblyResult<()> {
    let kinds: Vec<&str> = selected.iter().filter_map(|layer| match layer { RasterLayerNode::Adjustment { adjustment_kind, .. } => Some(adjustment_kind.as_str()), _ => None }).collect();
    if selected.is_empty() || kinds.len() != selected.len() { return Ok(()); }
    let kind = kinds[0];
    let same = kinds.iter().all(|other| *other == kind);
    let enabled = selected.iter().all(|layer| layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable));
    let ids = || ui_value_list(selected.iter().map(|layer| ui_value_text(layer_node_id(layer))).collect::<UiAssemblyResult<Vec<_>>>()?);
    let bind = |field: &str, value: Option<semio_plugin::UiValue>| {
        let mut args = vec![("field", ui_value_text(field)?), ("layerIds", ids()?)];
        if let Some(value) = value { args.push(("value", value)); }
        raster_action("patchLayers", Some(ui_value_map(args)?))
    };
    let (action, args) = bind("adjustmentKind", None)?;
    let mut picker = ui::select(text(if same { kind } else { "" })?).try_id(format!("{ROOT}.adjustmentKind.input")).map_err(|_| capacity())?.try_label(labels.adjustment_layer.as_str()).map_err(|_| capacity())?;
    for option in semio_s_artifact_raster_raster_model::RASTER_ADJUSTMENT_KINDS {
        picker = picker.try_item(text(option)?, ui_label(parameters::kind_label(option, labels).as_str())?).map_err(|_| capacity())?;
    }
    let mut picker = picker.try_on_with(Trigger::Change, action, args.ok_or_else(capacity)?).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    picker.disabled = !enabled;
    rows.push(ui::tree_item(ui_label(labels.adjustment_layer.as_str())?).try_id(format!("{ROOT}.adjustmentKind")).map_err(|_| capacity())?.try_child(picker).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?);
    if !same { return Ok(()); }
    let stated = |layer: &RasterLayerNode, name: &str| match layer { RasterLayerNode::Adjustment { params, .. } => params.get(name).cloned(), _ => None };
    let first = |name: &str| stated(selected[0], name);
    let mixed = |name: &str| selected.iter().skip(1).any(|layer| stated(layer, name) != stated(selected[0], name));
    let targets: Vec<&str> = selected.iter().map(|layer| layer_node_id(layer)).collect();
    let editor = parameters::Editor { kind, prefix: ROOT, stated: &first, mixed: &mixed, bind: &bind, layers: &targets, enabled, live: true, labels };
    rows.extend(editor.rows()?);
    if let [layer] = selected {
        let channel = first("channel").and_then(|value| value.as_str().map(str::to_string)).unwrap_or_default();
        if let Some(image) = parameters::pixels_below(&document.layers, layer_node_id(layer)).and_then(|below| parameters::layer_image(document, below)) {
            rows.extend(parameters::histogram_row(&format!("{ROOT}.histogram"), &image, &channel, labels)?);
        }
    }
    Ok(())
}

/// 🧺️ The tree of one tab: a section per non-empty group of rows, else one row saying what the tab needs.
fn tab(sections: Vec<(&str, LabelText, Vec<BuiltNode>)>, hint: LabelText) -> UiAssemblyResult<BuiltNode> {
    let mut tree = PanelTreeBuilder::new(ROOT)?;
    let empty = sections.iter().all(|(_, _, rows)| rows.is_empty());
    for (key, label, rows) in sections {
        if empty {
            let row = ui::tree_item(ui_label(hint.as_str())?).try_id(format!("{ROOT}.{key}.hint")).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
            return tree.section(format!("{ROOT}.{key}"), Some(ui_label(label.as_str())?), true, semio_plugin::ui_node_list([Ok(row)])?)?.build();
        }
        if !rows.is_empty() {
            tree = tree.section(format!("{ROOT}.{key}"), Some(ui_label(label.as_str())?), true, semio_plugin::ui_node_list(rows.into_iter().map(Ok))?)?;
        }
    }
    tree.build()
}

fn chosen<'a>(document: &'a RasterDocument, selected_ids: &[String]) -> Vec<&'a RasterLayerNode> {
    selected_ids.iter().filter_map(|id| find_layer(&document.layers, id)).collect()
}

/// 🔍️ The inspection tab: what the selected layers are, their content and their adjustment.
pub fn render(document: &RasterDocument, _runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let selected = chosen(document, selected_ids);
    let mut rows = Vec::new();
    let mut parameter_rows = Vec::new();
    if !selected.is_empty() {
        for (field, label) in [("name", labels.name), ("visible", labels.visible), ("locked", labels.locked), ("clipping", labels.clipping_mask), ("opacity", labels.opacity), ("blendMode", labels.blend_mode)] {
            rows.push(field_row(field, label, &selected, labels, document)?);
        }
        if selected.iter().all(|layer| matches!(layer, RasterLayerNode::Pixel { .. })) {
            rows.push(field_row("alphaLocked", labels.alpha_lock, &selected, labels, document)?);
        }
        adjustment_rows(document, &selected, labels, &mut parameter_rows)?;
        if selected.iter().all(|layer| matches!(layer, RasterLayerNode::Pixel { .. })) {
            rows.push(field_row("width", labels.width, &selected, labels, document)?);
            rows.push(field_row("height", labels.height, &selected, labels, document)?);
        }
        if let [layer @ RasterLayerNode::Pixel { content: Some(held), .. }] = selected.as_slice() {
            let enabled = layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.editable);
            content::rows(layer_node_id(layer), held, enabled, labels, &mut rows)?;
        }
    }
    tab(vec![("properties", labels.inspection, rows), ("adjustment", labels.adjustment_layer, parameter_rows)], labels.inspect_hint)
}

/// 📐️ The arrange tab: transform and mask of the selected layers, then the actions on them and the groups they can move into.
pub fn render_arrange(document: &RasterDocument, runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let selected = chosen(document, selected_ids);
    let mut transform_rows = Vec::new();
    let mut mask_rows = Vec::new();
    let mut action_rows = Vec::new();
    let mut move_source = None;
    let mut groups = Vec::new();
    if !selected.is_empty() {
        if selected.iter().all(|layer| matches!(layer, RasterLayerNode::Pixel { .. } | RasterLayerNode::Group { .. })) {
            transform_rows.push(field_row("transformX",labels.position_x,&selected,labels,document)?);
            transform_rows.push(field_row("transformY",labels.position_y,&selected,labels,document)?);
            for (field,label) in [("transformScaleX",labels.scale_x),("transformScaleY",labels.scale_y),("transformRotation",labels.rotation),("transformShearX",labels.shear_x),("transformSkewY",labels.skew_vertically)] {transform_rows.push(field_row(field,label,&selected,labels,document)?);}
            transform_rows.extend(size::transform_options(runtime, labels)?);
            mask_rows.push(field_row("maskPresent", labels.mask_present, &selected, labels, document)?);
            if selected.iter().all(|layer| value(layer, "maskPresent", document) == "true") {
                mask_rows.push(field_row("maskEnabled", labels.mask_enabled, &selected, labels, document)?);
                if runtime.paint_target == "mask" {
                    mask_rows.push(field_row("maskInvert", labels.mask_invert, &selected, labels, document)?);
                    mask_rows.push(field_row("maskLinked", labels.mask_linked, &selected, labels, document)?);
                    for (field,label) in [("maskX",labels.mask_x),("maskY",labels.mask_y),("maskScaleX",labels.mask_scale_x),("maskScaleY",labels.mask_scale_y),("maskRotation",labels.mask_rotation),("maskShearX",labels.mask_shear_x),("maskWidth",labels.mask_width),("maskHeight",labels.mask_height)] {
                        mask_rows.push(field_row(field,label,&selected,labels,document)?);
                    }
                }
            }
        }
    }
    if selected.len() == 1 {
        let id=layer_node_id(selected[0]);
        let duplicate=crate::duplicate_layer_plan(document,id).is_ok();
        let delete=layer_protection(&document.layers,id).is_some_and(|policy|policy.structural);
        for (key,command,label,enabled) in [("duplicate","duplicateLayer",labels.duplicate_layer,duplicate),("delete","deleteLayer",labels.delete_layer,delete)] {
            let (action,args)=raster_action(command,Some(ui_value_map([("layerId",ui_value_text(id)?)])?))?;
            let mut row=ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_|capacity())?.disabled(!enabled);
            if !enabled {row=row.description(text(labels.locked_hint.as_str())?);}
            action_rows.push(row.target(activation_target((action,args))?).try_build().map_err(|_|capacity())?);
        }
        let supported=crate::merge_down_plan(document,id).is_ok();
        let (action,args)=raster_action("mergeDown",Some(ui_value_map([("layerId",ui_value_text(id)?)])?))?;
        action_rows.push(ui::tree_item(ui_label(labels.merge_down.as_str())?).try_id(format!("{ROOT}.merge-down")).map_err(|_|capacity())?.description(text(labels.merge_down_hint.as_str())?).disabled(!supported)
            .target(activation_target((action,args))?).try_build().map_err(|_|capacity())?);
    }
    if !selected.is_empty() {
        use semio_s_artifact_raster_raster_editor_session::layer_selection::selected_roots;
        let roots = selected_roots(&document.layers, selected_ids);
        let movable = roots.iter().all(|layer| layer_protection(&document.layers, layer_node_id(layer)).is_some_and(|policy| policy.structural));
        let grouped = movable && roots.iter().any(|layer| matches!(layer, RasterLayerNode::Group { .. }));
        let mergeable = semio_s_artifact_raster_raster_merge_set::merge_set(&document.layers, selected_ids).is_ok();
        for (key, command, label, hint, enabled) in [
            ("group", "groupLayers", labels.group_layers, labels.locked_hint, movable),
            ("ungroup", "ungroupLayers", labels.ungroup_layers, labels.locked_hint, grouped),
            ("raise", "raiseLayers", labels.raise_layers, labels.locked_hint, movable),
            ("lower", "lowerLayers", labels.lower_layers, labels.locked_hint, movable),
            ("merge", "mergeLayers", labels.merge_layers, labels.merge_layers_hint, mergeable),
        ] {
            let (action, args) = raster_action(command, None)?;
            let mut row = ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.disabled(!enabled);
            if !enabled && (key == "merge" || !movable) { row = row.description(text(hint.as_str())?); }
            action_rows.push(row.target(activation_target((action, args))?).try_build().map_err(|_| capacity())?);
        }
        if let Some(first) = roots.first().copied().filter(|_| movable) {
            move_source = Some(first);
            enterable_groups(&document.layers, &roots, &mut groups);
            groups.retain(|group| require_layer_edit(&document.layers, layer_node_id(group), false).is_ok());
        }
    }
    if let Some(first) = move_source {
        for group in groups.into_iter().take(MOVE_INTO_ROWS) {
            let args = ui_value_map([("layerId", ui_value_text(layer_node_id(first))?), ("targetRowId", ui_value_text(layer_node_id(group))?), ("dropPosition", ui_value_text("inside")?)])?;
            let (action, args) = raster_action("moveLayer", Some(args))?;
            let title = labels.move_into_group.fill(&[("name", layer_name(group))]).into_string();
            action_rows.push(ui::tree_item(ui_label(&title)?).try_id(format!("{ROOT}.move-into.{}", layer_node_id(group))).map_err(|_| capacity())?.target(activation_target((action, args))?).try_build().map_err(|_| capacity())?);
        }
    }
    tab(vec![("transform", labels.transform_section, transform_rows), ("mask", labels.mask_section, mask_rows), ("actions", labels.layer_actions, action_rows)], labels.inspect_hint)
}

/// 🪄️ The selection tab of the one selected layer.
pub fn render_selection(document: &RasterDocument, runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let mut selection_rows = Vec::new();
    let mut stroke_rows = Vec::new();
    if let [layer] = chosen(document, selected_ids)[..] {
        selection_rows = operations::selection(document, runtime, layer, labels)?;
        stroke_rows = stroke::render(document, runtime, layer, labels)?;
    }
    tab(vec![("selection", labels.selection_section, selection_rows), ("stroke", labels.stroke_section, stroke_rows)], labels.single_layer_hint)
}

/// 🎛️ The filter tab of the one selected layer. While it holds a filter draft it shows only the filter, like a dialog.
pub fn render_filter(document: &RasterDocument, runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let mut filter_rows = Vec::new();
    let mut pixel_rows = Vec::new();
    if let [layer] = chosen(document, selected_ids)[..] {
        if runtime.paint_target != "mask" {
            filter_rows = operations::filter(document, runtime, layer, labels)?;
        }
        if !operations::drafting(runtime, layer) {
            pixel_rows = operations::pixels(document, runtime, layer, labels)?;
        }
    }
    tab(vec![("filter", labels.filter, filter_rows), ("operations", labels.pixel_section, pixel_rows)], labels.single_layer_hint)
}

/// 🎨️ The colours tab. Painting a mask of selected layers takes the mask value, so it offers no colours then.
pub fn render_colors(runtime: &RasterConfig, selected_ids: &[String], labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let mut rows = Vec::new();
    if selected_ids.is_empty() || runtime.paint_target != "mask" {
        rows = colors::rows(runtime, labels)?;
        let used: usize = 2 + rows.iter().map(node_count).sum::<usize>();
        rows.extend(colors::swatches(runtime, labels, ui::TREE_WINDOW_BODY_NODE_BUDGET.saturating_sub(used))?);
    }
    tab(vec![("colors", labels.colors_section, rows)], labels.mask_colors_hint)
}

pub const RASTER_PLAY_BODY_IMAGE: &str = "raster.play.image";
pub const RASTER_PLAY_IMAGE_TAB_ID: &str = "raster.panel.image";

/// 🖼️ The tab of the settings of the whole image, reachable whatever is selected.
pub fn image_definition() -> PanelTabDefinition {
    PanelTabDefinition { kind: PanelTabKind::App(RASTER_PLAY_IMAGE_TAB_ID.into()), label: LocalizedLabel::native("Image", "Bild"), group: PanelGroup::Details, body_key: Some(RASTER_PLAY_BODY_IMAGE.into()), children: Vec::new() }
}

/// 🖼️ View aids, guides, canvas size and image size.
pub fn render_image(document: &RasterDocument, runtime: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let [canvas_rows, image_rows] = size::render(document, runtime, labels)?;
    let mut tree = PanelTreeBuilder::new("raster-image")?;
    let [view_rows, guide_rows] = view_aids::render(document, runtime, labels)?;
    for (key, label, section) in [("view", labels.view_aids, view_rows), ("guides", labels.show_guides, guide_rows), ("canvas-size", labels.canvas_size, canvas_rows), ("image-size", labels.image_size, image_rows)] {
        tree = tree.section(format!("{ROOT}.{key}"), Some(ui_label(label.as_str())?), true, semio_plugin::ui_node_list(section.into_iter().map(Ok))?)?;
    }
    tree.build()
}

#[cfg(test)]
#[path = "🧪️tests/🎛️selection/🦀️.rs"]
mod tests;
