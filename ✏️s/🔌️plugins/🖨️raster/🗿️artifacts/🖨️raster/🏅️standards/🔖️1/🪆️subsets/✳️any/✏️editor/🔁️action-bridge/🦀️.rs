//! 🎯️ Host-action bridge from shell actions into the closed command channel: key folding and argument decoding.

use super::*;
use semio_s_artifact_raster_raster_editor_commands::RasterCommand;
use semio_plugin::Fault;
use semio_plugin::{FaultCode, FaultOrigin};

fn snake(key: &str) -> String {
    let mut out = String::with_capacity(key.len() + 4);
    for ch in key.chars() {
        if ch.is_ascii_uppercase() {
            out.push('_');
            out.push(ch.to_ascii_lowercase());
        } else {
            out.push(ch);
        }
    }
    out
}

fn camel(key: &str) -> String {
    let mut out = String::with_capacity(key.len());
    let mut upper = false;
    for ch in key.chars() {
        if ch == '_' {
            upper = true;
        } else if upper {
            out.push(ch.to_ascii_uppercase());
            upper = false;
        } else {
            out.push(ch);
        }
    }
    out
}

fn put(entries: &mut Vec<(String, semio_framework_value::DslValue)>, key: &str, value: semio_framework_value::DslValue) {
    entries.retain(|(existing, _)| existing != key);
    entries.push((key.to_string(), value));
}

/// 🔢️ The host's JSON round trip turns every integer into `Number::Float`; the exact-integer
/// codecs refuse `Float(1.0)`, so whole finite floats are restored to `UInt`/`Int` (every `f64`
/// field accepts any `Number` variant, so nothing else changes).
fn integral(value: semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    match value {
        semio_framework_value::DslValue::Number(semio_framework_value::Number::Float(float)) if float.is_finite() && float.fract() == 0.0 && float.abs() < 9.007_199_254_740_992e15 => {
            if float >= 0.0 { semio_framework_value::DslValue::Number(semio_framework_value::Number::UInt(float as u64)) } else { semio_framework_value::DslValue::Number(semio_framework_value::Number::Int(float as i64)) }
        }
        semio_framework_value::DslValue::Array(items) => semio_framework_value::DslValue::Array(items.into_iter().map(integral).collect()),
        semio_framework_value::DslValue::Object(entries) => semio_framework_value::DslValue::Object(entries.into_iter().map(|(key, value)| (key, integral(value))).collect()),
        other => other,
    }
}

/// 🔁️ Emits every key of `args` under BOTH spellings (`FromValue` ignores keys it does not know)
/// after applying `aliases` (snake_case source → destination).
fn fold(args: Option<&semio_framework_value::DslValue>, aliases: &[(&str, &str)]) -> semio_framework_value::DslValue {
    let mut entries: Vec<(String, semio_framework_value::DslValue)> = Vec::new();
    if let Some(semio_framework_value::DslValue::Object(object)) = args {
        for (key, value) in object {
            let mut key = snake(key);
            if let Some((_, to)) = aliases.iter().find(|(from, _)| *from == key) {
                key = (*to).to_string();
            }
            let value = integral(value.clone());
            put(&mut entries, &camel(&key), value.clone());
            put(&mut entries, &key, value);
        }
    }
    semio_framework_value::DslValue::Object(entries)
}

fn patch_args(args: Option<&semio_framework_value::DslValue>, aliases: &[(&str, &str)]) -> semio_framework_value::DslValue {
    let mut value = fold(args, aliases);
    if let semio_framework_value::DslValue::Object(entries) = &mut value {
        for (key, value) in entries {
            if key == "value" && !matches!(value, semio_framework_value::DslValue::String(_)) { *value = semio_framework_value::DslValue::String(semio_framework_pack_json::to_string(&semio_framework_pack_json::from_dsl_value(value))); }
        }
    }
    value
}

/// 🧯️ The host cancel of a press carries no value; it decodes as the empty one.
fn valued(mut value: semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    if let semio_framework_value::DslValue::Object(entries) = &mut value {
        if !entries.iter().any(|(key, _)| key == "value") {
            entries.push(("value".into(), semio_framework_value::DslValue::String(String::new())));
        }
    }
    value
}

fn decode<T: semio_framework_value::FromValue>(action: &str, value: semio_framework_value::DslValue) -> Result<T, Fault> {
    T::from_value(value).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), format!("raster action '{action}' arguments do not decode: {error}")))
}

fn number_input(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<semio_framework_value::DslValue, Fault> {
    let mut folded = fold(args, &[]);
    if let semio_framework_value::DslValue::Object(entries) = &mut folded {
        for (key, value) in entries {
            if key == "value" {
                if let semio_framework_value::DslValue::String(text) = value {
                    let number = text.parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(|| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), format!("raster action '{action}' requires a finite number")))?;
                    *value = semio_framework_value::ToValue::to_value(&number);
                }
            }
        }
    }
    Ok(folded)
}

/// 🎛️ A filter dispatch that states no parameters means none.
fn filter_args(mut folded: semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    if let semio_framework_value::DslValue::Object(entries) = &mut folded {
        if entries.iter().all(|(key, _)| key != "params") { entries.push(("params".to_string(), semio_framework_value::DslValue::Object(Vec::new()))); }
    }
    folded
}

/// 🔢️ A parameter typed into an input arrives as text: a number is read as one, a choice stays text.
fn parameter_input(args: Option<&semio_framework_value::DslValue>) -> semio_framework_value::DslValue {
    let mut folded = fold(args, &[]);
    if let semio_framework_value::DslValue::Object(entries) = &mut folded {
        for (key, value) in entries {
            if key != "value" { continue; }
            if let semio_framework_value::DslValue::String(text) = value {
                if let Some(number) = text.parse::<f64>().ok().filter(|number| number.is_finite()) { *value = integral(semio_framework_value::ToValue::to_value(&number)); }
            }
        }
    }
    folded
}

fn mask_selection_args(args:Option<&semio_framework_value::DslValue>)->Result<semio_framework_value::DslValue,Fault> {
    let Some(semio_framework_value::DslValue::Object(entries))=args else{return Err(Fault::from("raster.mask-intent-invalid"));};
    if entries.len()!=2||!entries.iter().any(|(key,_)|matches!(key.as_str(),"layerId"|"layer_id"))||!entries.iter().any(|(key,_)|matches!(key.as_str(),"expectedImageKey"|"expected_image_key")){return Err(Fault::from("raster.mask-intent-invalid"));}
    Ok(fold(args,&[]))
}

/// 🔤️ A content edit from a form control arrives as `{layerId, field, value}` with the value typed as text.
fn content_field(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<semio_framework_value::DslValue, Fault> {
    const NUMBERS: [&str; 12] = ["size", "weight", "lineHeight", "boxWidth", "x", "y", "width", "height", "radius", "x2", "y2", "sides"];
    let refused = || Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), format!("raster action '{action}' requires a valid value"));
    let mut folded = fold(args, &[("id", "layer_id")]);
    let semio_framework_value::DslValue::Object(entries) = &mut folded else { return Ok(folded) };
    let text = |key: &str| entries.iter().find_map(|(existing, value)| match value { semio_framework_value::DslValue::String(value) if existing == key => Some(value.clone()), _ => None });
    let (Some(field), Some(value)) = (text("field"), entries.iter().find(|(key, _)| key == "value").map(|(_, value)| value.clone())) else { return Ok(folded) };
    let value = match value {
        semio_framework_value::DslValue::String(typed) if NUMBERS.contains(&field.as_str()) || field == "strokeWidth" => integral(semio_framework_value::ToValue::to_value(&typed.trim().parse::<f64>().ok().filter(|number| number.is_finite()).ok_or_else(refused)?)),
        semio_framework_value::DslValue::String(typed) if field == "italic" => semio_framework_value::ToValue::to_value(&typed.parse::<bool>().map_err(|_| refused())?),
        value => value,
    };
    put(entries, &snake(&field), value.clone());
    put(entries, &field, value);
    Ok(folded)
}

/// 📍️ A shape placed by a drag or a click states no polygon points.
fn shape_points(mut folded: semio_framework_value::DslValue) -> semio_framework_value::DslValue {
    if let semio_framework_value::DslValue::Object(entries) = &mut folded {
        for name in ["xs", "ys"] {
            if entries.iter().all(|(key, _)| key != name) { entries.push((name.to_string(), semio_framework_value::DslValue::Array(Vec::new()))); }
        }
    }
    folded
}

pub fn command_from_action(action: &str, args: Option<&semio_framework_value::DslValue>) -> Result<RasterCommand, Fault> {
    const LAYER: &[(&str, &str)] = &[("id", "layer_id")];
    let plain = || fold(args, &[]);
    let layer = || fold(args, LAYER);
    Ok(match action {
        "exportPng" => RasterCommand::ExportPng(decode(action, plain())?),
        "exportJpeg" => RasterCommand::ExportJpeg(decode(action, plain())?),
        "exportBmp" => RasterCommand::ExportBmp(decode(action, plain())?),
        "exportTiff" => RasterCommand::ExportTiff(decode(action, plain())?),
        "exportGif" => RasterCommand::ExportGif(decode(action, plain())?),
        "exportWebp" => RasterCommand::ExportWebp(decode(action, plain())?),
        "exportSvg" => RasterCommand::ExportSvg(decode(action, plain())?),
        "exportPdf" => RasterCommand::ExportPdf(decode(action, plain())?),
        "exportJson" => RasterCommand::ExportJson(decode(action, plain())?),
        "exportPsd" => RasterCommand::ExportPsd(decode(action, plain())?),
        "importPng" => RasterCommand::ImportPng(decode(action, plain())?),
        "importCube" => RasterCommand::ImportCube(decode(action, plain())?),
        "importCubeFile" => RasterCommand::ImportCubeFile(decode(action, plain())?),
        "addLayer" => RasterCommand::AddLayer(decode(action, plain())?),
        "flattenLayers" => RasterCommand::FlattenLayers(decode(action, plain())?),
        "mergeDown" => RasterCommand::MergeDown(decode(action, plain())?),
        "paintStroke" => RasterCommand::PaintStroke(decode(action, layer())?),
        "fillRegion" => RasterCommand::FillRegion(decode(action, layer())?),
        "magicErase" => RasterCommand::MagicErase(decode(action, layer())?),
        "applyFilter" => RasterCommand::ApplyFilter(decode(action, filter_args(layer()))?),
        "paintGradient" => RasterCommand::PaintGradient(decode(action, layer())?),
        "retouchStroke" => RasterCommand::RetouchStroke(decode(action, layer())?),
        "transformLayer" => RasterCommand::TransformLayer(decode(action, layer())?),
        "transformSelection" => RasterCommand::TransformSelection(decode(action, layer())?),
        "nudgeLayer" => RasterCommand::NudgeLayer(decode(action, plain())?),
        "resizeImage" => RasterCommand::ResizeImage(decode(action, plain())?),
        "changeCanvasSize" => RasterCommand::ChangeCanvasSize(decode(action, plain())?),
        "cropCanvas" => RasterCommand::CropCanvas(decode(action, plain())?),
        "transformCanvas" => RasterCommand::TransformCanvas(decode(action, plain())?),
        "setSizeOption" => RasterCommand::SetSizeOption(decode(action, patch_args(args, &[]))?),
        "setViewAid" => RasterCommand::SetViewAid(decode(action, patch_args(args, &[]))?),
        "addGuide" => RasterCommand::AddGuide(decode(action, number_input(action, args)?)?),
        "moveGuide" => RasterCommand::MoveGuide(decode(action, number_input(action, args)?)?),
        "removeGuide" => RasterCommand::RemoveGuide(decode(action, plain())?),
        "clearGuides" => RasterCommand::ClearGuides(decode(action, plain())?),
        "setPaintTool" => RasterCommand::SetPaintTool(decode(action, parameter_input(Some(&fold(args, &[("pressed", "value")]))))?),
        "transformImage" => RasterCommand::TransformImage(decode(action, layer())?),
        "fillSelection" => RasterCommand::FillSelection(decode(action, layer())?),
        "strokeSelection" => RasterCommand::StrokeSelection(decode(action, layer())?),
        "strokeShape" => RasterCommand::StrokeShape(decode(action, layer())?),
        "maskFromSelection" => RasterCommand::MaskFromSelection(decode(action, mask_selection_args(args)?)?),
        "dropLayerKind" => RasterCommand::DropLayerKind(decode(action, plain())?),
        "setLayerVisible" => RasterCommand::SetLayerVisible(decode(action, layer())?),
        "toggleLayerVisible" => RasterCommand::ToggleLayerVisible(decode(action, layer())?),
        "deleteLayer" => RasterCommand::DeleteLayer(decode(action, layer())?),
        "duplicateLayer" => RasterCommand::DuplicateLayer(decode(action, layer())?),
        "patchLayer" => RasterCommand::PatchLayer(decode(action, patch_args(args, LAYER))?),
        "patchLayers" => RasterCommand::PatchLayers(decode(action, patch_args(args, &[("ids", "layer_ids")]))?),
        "moveLayer" => RasterCommand::MoveLayer(decode(action, fold(args, &[("id", "layer_id"), ("target_id", "target_row_id"), ("position", "drop_position")]))?),
        "groupLayers" => RasterCommand::GroupLayers(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "ungroupLayers" => RasterCommand::UngroupLayers(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "raiseLayers" => RasterCommand::RaiseLayers(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "lowerLayers" => RasterCommand::LowerLayers(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "layersToTop" => RasterCommand::LayersToTop(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "layersToBottom" => RasterCommand::LayersToBottom(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "selectLayerAbove" => RasterCommand::SelectLayerAbove(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "selectLayerBelow" => RasterCommand::SelectLayerBelow(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "extendLayersAbove" => RasterCommand::ExtendLayersAbove(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "extendLayersBelow" => RasterCommand::ExtendLayersBelow(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "mergeLayers" => RasterCommand::MergeLayers(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "addTextLayer" => RasterCommand::AddTextLayer(decode(action, plain())?),
        "addShapeLayer" => RasterCommand::AddShapeLayer(decode(action, shape_points(plain()))?),
        "editLayerContent" => RasterCommand::EditLayerContent(decode(action, content_field(action, args)?)?),
        "rasterizeLayer" => RasterCommand::RasterizeLayer(decode(action, layer())?),
        "commitTextEdit" => RasterCommand::CommitTextEdit(decode(action, plain())?),
        "setShapeKind" => RasterCommand::SetShapeKind(decode(action, plain())?),
        "beginTextEdit" => RasterCommand::BeginTextEdit(decode(action, plain())?),
        "cancelTextEdit" => RasterCommand::CancelTextEdit(decode(action, plain())?),
        "setBrushSize" => RasterCommand::SetBrushSize(decode(action, fold(args, &[("size", "value")]))?),
        "setBrushColor" => RasterCommand::SetBrushColor(decode(action, plain())?),
        "setBrushHardness" => RasterCommand::SetBrushHardness(decode(action, plain())?),
        "setPaintTarget"=>RasterCommand::SetPaintTarget(decode(action,plain())?),
        "recenterComposite"=>RasterCommand::RecenterComposite(decode(action,plain())?),
        "deleteSelection" => RasterCommand::DeleteSelection(decode(action, plain())?),
        "duplicateSelection" => RasterCommand::DuplicateSelection(decode(action, plain())?),
        "toggleDropShadow" => RasterCommand::ToggleDropShadow(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "toggleOutline" => RasterCommand::ToggleOutline(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "selectOpaquePixels" => RasterCommand::SelectOpaquePixels(decode(action, plain())?),
        "selectAllPixels" => RasterCommand::SelectAllPixels(decode(action, plain())?),
        "deselectPixels" => RasterCommand::DeselectPixels(decode(action, plain())?),
        "invertPixelSelection" => RasterCommand::InvertPixelSelection(decode(action, plain())?),
        "increaseBrushSize" => RasterCommand::IncreaseBrushSize(decode(action, plain())?),
        "decreaseBrushSize" => RasterCommand::DecreaseBrushSize(decode(action, plain())?),
        "swapColors" => RasterCommand::SwapColors(decode(action, plain())?),
        "editLayerStyle" => RasterCommand::EditLayerStyle(decode(action, valued(patch_args(args, &[])))?),
        "copyLayerStyle" => RasterCommand::CopyLayerStyle(decode(action, layer())?),
        "pasteLayerStyle" => RasterCommand::PasteLayerStyle(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "clearLayerStyle" => RasterCommand::ClearLayerStyle(decode(action, fold(args, &[("ids", "layer_ids")]))?),
        "setSecondaryColor" => RasterCommand::SetSecondaryColor(decode(action, plain())?),
        "increaseBrushHardness" => RasterCommand::IncreaseBrushHardness(decode(action, plain())?),
        "nextBrushPreset" => RasterCommand::NextBrushPreset(decode(action, plain())?),
        "previousBrushPreset" => RasterCommand::PreviousBrushPreset(decode(action, plain())?),
        "decreaseBrushHardness" => RasterCommand::DecreaseBrushHardness(decode(action, plain())?),
        "resetColors" => RasterCommand::ResetColors(decode(action, plain())?),
        "zoomIn" => RasterCommand::ZoomIn(decode(action, plain())?),
        "zoomOut" => RasterCommand::ZoomOut(decode(action, plain())?),
        "zoomToActualSize" => RasterCommand::ZoomToActualSize(decode(action, plain())?),
        "zoomToFit" => RasterCommand::ZoomToFit(decode(action, plain())?),
        "setSelectionMerge"=>RasterCommand::SetSelectionMerge(decode(action,plain())?),
        "selectPixels"=>return Err(Fault::from("selection intent requires original owned action arguments")),
        "setMaskValue"=>RasterCommand::SetMaskValue(decode(action,plain())?),
        "setFillTolerance" => RasterCommand::SetFillTolerance(decode(action, integral(number_input(action, args)?))?),
        "setSelectionRadius" => RasterCommand::SetSelectionRadius(decode(action, integral(number_input(action, args)?))?),
        "setFilterKind" => RasterCommand::SetFilterKind(decode(action, plain())?),
        "setFilterParameter" => RasterCommand::SetFilterParameter(decode(action, parameter_input(args))?),
        "setImageGrid" => RasterCommand::SetImageGrid(decode(action, patch_args(args, &[]))?),
        "setBrushOpacity" => RasterCommand::SetBrushOpacity(decode(action, fold(args, &[("opacity", "value")]))?),
        "setCompositeViewport" => RasterCommand::SetCompositeViewport(decode(action, plain())?),
        "setCamera" => RasterCommand::SetCamera(decode(action, plain())?),
        "setCameraZoom" => RasterCommand::SetCameraZoom(decode(action, fold(args, &[("value", "zoom")]))?),
        "setActiveExample" => RasterCommand::SetActiveExample(decode(action, fold(args, &[("id", "example_id"), ("value", "example_id")]))?),
        _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("the raster editor has no command for action '{action}'"))),
    })
}
