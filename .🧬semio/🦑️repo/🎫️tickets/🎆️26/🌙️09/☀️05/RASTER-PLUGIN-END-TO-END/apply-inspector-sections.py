#!/usr/bin/env python3
# Mounts the view, Canvas Size and Image Size inspector sections and the clipping toggle. Run once, from anywhere, after claiming the inspection folder.
import re,json
import sys
B="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
def sub(rel, old, new, count=1):
    p=B+rel
    s=open(p,encoding='utf-8').read()
    n=s.count(old)
    if n!=count: raise SystemExit(f"{rel}: expected {count} got {n}: {old[:80]!r}")
    s=s.replace(old,new)
    open(p,'w',encoding='utf-8').write(s)
d='📌️panels/🔍️inspection/'
f=d+'🦀️.rs'
sub(f,'mod parameters;\n','mod parameters;\n#[path = "📐️size/🦀️.rs"]\nmod size;\n')
sub(f,'        "locked" => layer_locked(layer).to_string(),\n','''        "locked" => layer_locked(layer).to_string(),
        "clipping" => { let (RasterLayerNode::Pixel { clipping, .. } | RasterLayerNode::Group { clipping, .. } | RasterLayerNode::Adjustment { clipping, .. }) = layer; clipping.to_string() }
''')
sub(f,'matches!(field, "locked" | "visible" | "maskPresent"','matches!(field, "locked" | "visible" | "clipping" | "maskPresent"')
sub(f,'("locked", labels.locked), ("opacity"','("locked", labels.locked), ("clipping", labels.clipping_mask), ("opacity"')
sub(f,'    tree.build()\n}','''    if selected.is_empty() {
        let view_rows = view_aids::render(document, runtime, labels)?;
        tree = tree.section(format!("{ROOT}.view"), Some(ui_label(labels.view_aids.as_str())?), false, semio_plugin::ui_node_list(view_rows.into_iter().map(Ok))?)?;
        let [canvas_rows, image_rows] = size::render(document, runtime, labels)?;
        tree = tree.section(format!("{ROOT}.canvas-size"), Some(ui_label(labels.canvas_size.as_str())?), false, semio_plugin::ui_node_list(canvas_rows.into_iter().map(Ok))?)?;
        tree = tree.section(format!("{ROOT}.image-size"), Some(ui_label(labels.image_size.as_str())?), false, semio_plugin::ui_node_list(image_rows.into_iter().map(Ok))?)?;
    }
    tree.build()
}''')
t=d+'🧪️tests/🎛️selection/🦀️.rs'
open(B+t,'a',encoding='utf-8').write('''
#[test]
fn inspector_offers_document_sections_only_without_a_selection() {
    let mut document = semio_s_artifact_raster_raster_model::io::text::snapshot::snapshot_wire_codec::empty_raster_snapshot();
    document.layers.push(semio_s_artifact_raster_raster_model::create_layer_of_kind("pixel"));
    let id = layer_node_id(&document.layers[0]).to_owned();
    for labels in [&RasterPlayLabels::NATIVE_EN, &RasterPlayLabels::NATIVE_DE] {
        for (ids, offered) in [(vec![], true), (vec![id.clone()], false)] {
            let tree = render(&document, &RasterConfig::default(), &ids, labels).unwrap();
            let mut pending = vec![&tree];
            let (mut nodes, mut sections) = (0, 0);
            while let Some(node) = pending.pop() {
                nodes += 1;
                sections += ["view", "canvas-size", "image-size"].iter().filter(|section| node.key.as_str() == format!("{ROOT}.{section}")).count();
                pending.extend(node.children.iter());
            }
            assert_eq!(sections, if offered { 3 } else { 0 });
            assert!(nodes <= semio_ui_contract::UI_DOCUMENT_NODES, "{nodes}");
            let text = semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(semio_plugin::built_to_component_tree(tree)).unwrap();
            for command in ["setViewAid", "setSizeOption", "changeCanvasSize", "resizeImage"] { assert_eq!(text.contains(command), offered, "{command}"); }
        }
    }
    semio_s_artifact_raster_raster_model::snapshot::retire_raster_snapshot(document);
}
''')
v=d+'🧭️view-aids/🦀️.rs'
sub(v,"/// 📏️ The most guides the panel lists; all of them stay reachable on the canvas.\nconst LISTED_GUIDES: usize = 32;","/// 📏️ The most guides the panel lists, two rows each inside one fixed-capacity section; all of them stay reachable on the canvas.\nconst LISTED_GUIDES: usize = 12;")
import os
os.makedirs(B+d+'📐️size',exist_ok=True)
open(B+d+'📐️size/🦀️.rs','w',encoding='utf-8').write('''//! 📐️ The Canvas Size and Image Size forms: typed sides, anchor, resampling filter and kept proportions are session state,
//! and one row applies each form as its document command.
use super::*;
use semio_plugin::UiValue;
use semio_s_artifact_raster_raster_editor_session::config::{RASTER_CANVAS_ANCHORS, RASTER_RESAMPLING_FILTERS};
use semio_s_artifact_raster_raster_editor_session::ui_value_number;

fn row(key: &str, label: LabelText, child: BuiltNode) -> UiAssemblyResult<BuiltNode> {
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.try_child(child).map_err(|_| capacity())?.try_build().map_err(|_| capacity())
}

fn option(field: &str) -> UiAssemblyResult<(semio_plugin::ActionId, UiValue)> {
    let (action, args) = raster_action("setSizeOption", Some(ui_value_map([("field", ui_value_text(field)?)])?))?;
    Ok((action, args.ok_or_else(capacity)?))
}

fn side(key: &str, field: &str, label: LabelText, value: u32) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option(field)?;
    let input = ui::input(InputKind::Number).value(text(&value.to_string())?).min(1.0).max(16_384.0).step(1.0).commit(text("blur")?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Commit, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, label, input)
}

fn choice(key: &str, field: &str, label: LabelText, value: &str, items: &[(&str, LabelText)]) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option(field)?;
    let mut input = ui::select(text(value)?).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(label.as_str()).map_err(|_| capacity())?;
    for (item, name) in items {
        input = input.try_item(text(item)?, ui_label(name.as_str())?).map_err(|_| capacity())?;
    }
    row(key, label, input.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?)
}

fn constrain(key: &str, on: bool, labels: &RasterPlayLabels) -> UiAssemblyResult<BuiltNode> {
    let (action, args) = option("constrain")?;
    let input = ui::toggle(on).try_id(format!("{ROOT}.{key}.input")).map_err(|_| capacity())?.try_label(labels.constrain_proportions.as_str()).map_err(|_| capacity())?.try_on_with(Trigger::Change, action, args).map_err(|_| capacity())?.try_build().map_err(|_| capacity())?;
    row(key, labels.constrain_proportions, input)
}

fn apply(key: &str, label: LabelText, command: &str, width: u32, height: u32, choice: (&'static str, &str)) -> UiAssemblyResult<BuiltNode> {
    let args = ui_value_map([("width", ui_value_number(f64::from(width))), ("height", ui_value_number(f64::from(height))), (choice.0, ui_value_text(choice.1)?), ("constrain", UiValue::Bool(false))])?;
    let target = raster_action(command, Some(args))?;
    ui::tree_item(ui_label(label.as_str())?).try_id(format!("{ROOT}.{key}")).map_err(|_| capacity())?.target(activation_target(target)?).try_build().map_err(|_| capacity())
}

/// 🎛️ The rows of the canvas size section and of the image size section.
pub(super) fn render(document: &RasterDocument, config: &RasterConfig, labels: &RasterPlayLabels) -> UiAssemblyResult<[Vec<BuiltNode>; 2]> {
    let form = config.size_options.against(document.canvas.width, document.canvas.height);
    let anchor_names = [labels.anchor_top_left, labels.anchor_top, labels.anchor_top_right, labels.anchor_left, labels.anchor_center, labels.anchor_right, labels.anchor_bottom_left, labels.anchor_bottom, labels.anchor_bottom_right];
    let filter_names = [labels.resample_nearest, labels.resample_bilinear, labels.resample_bicubic, labels.resample_lanczos];
    let anchors: Vec<_> = RASTER_CANVAS_ANCHORS.into_iter().zip(anchor_names).collect();
    let filters: Vec<_> = RASTER_RESAMPLING_FILTERS.into_iter().zip(filter_names).collect();
    Ok([
        vec![
            side("canvas-width", "canvasWidth", labels.canvas_width, form.canvas_width)?,
            side("canvas-height", "canvasHeight", labels.canvas_height, form.canvas_height)?,
            choice("canvas-anchor", "anchor", labels.anchor, &form.anchor, &anchors)?,
            constrain("canvas-constrain", form.constrain, labels)?,
            apply("canvas-apply", labels.apply_canvas_size, "changeCanvasSize", form.canvas_width, form.canvas_height, ("anchor", &form.anchor))?,
        ],
        vec![
            side("image-width", "imageWidth", labels.image_width, form.image_width)?,
            side("image-height", "imageHeight", labels.image_height, form.image_height)?,
            choice("image-filter", "filter", labels.resampling, &form.filter, &filters)?,
            constrain("image-constrain", form.constrain, labels)?,
            apply("image-apply", labels.apply_image_size, "resizeImage", form.image_width, form.image_height, ("filter", &form.filter))?,
        ],
    ])
}
''')
j=B+d+'🧪️tests/🧫️fixtures/🎛️selection/🔣️.json'
s=open(j,encoding='utf-8').read()
head,tail=s[:s.index('"singlePixelSections"')],s[s.index('"singlePixelSections"'):]
tail=re.sub(r'("properties"\s*:\s*)(\d+)',lambda m:m.group(1)+str(int(m.group(2))+1),tail,count=2)
open(j,'w',encoding='utf-8').write(head+tail)
