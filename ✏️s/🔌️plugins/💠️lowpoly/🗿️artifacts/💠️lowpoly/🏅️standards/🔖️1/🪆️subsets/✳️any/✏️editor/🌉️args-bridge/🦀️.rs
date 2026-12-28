//! 🌉️ Lowpoly action bridge: folds the host `{action, args}` vocabulary into the snake_case `FromValue` payloads of the command nodes and builds the typed `LowpolyCommand` from an action name.


//#region 🔖️ActionBridge
use super::*;
use semio_framework_value::DslValue;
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

fn put(entries: &mut Vec<(String, DslValue)>, key: &str, value: DslValue) {
    entries.retain(|(existing, _)| existing != key);
    entries.push((key.to_string(), value));
}

/// 🔢️ The host's JSON round trip turns every integer into `Number::Float`; integer codecs decode exact
/// integers only, so whole finite floats get their integer variant back.
fn integral(value: DslValue) -> DslValue {
    match value {
        DslValue::Number(semio_framework_value::Number::Float(float)) if float.is_finite() && float.fract() == 0.0 && float.abs() < 9.007_199_254_740_992e15 => {
            if float >= 0.0 { DslValue::Number(semio_framework_value::Number::UInt(float as u64)) } else { DslValue::Number(semio_framework_value::Number::Int(float as i64)) }
        }
        DslValue::Array(items) => DslValue::Array(items.into_iter().map(integral).collect()),
        DslValue::Object(entries) => DslValue::Object(entries.into_iter().map(|(key, value)| (key, integral(value))).collect()),
        other => other,
    }
}

/// 🔁️ Snake-cases every key, applies `aliases` (source → destination, never overwriting a present
/// destination) and seeds `defaults` for keys still absent.
pub(super) fn fold(args: Option<&DslValue>, aliases: &[(&str, &str)], defaults: &[(&str, DslValue)]) -> Vec<(String, DslValue)> {
    let mut entries: Vec<(String, DslValue)> = Vec::new();
    if let Some(DslValue::Object(object)) = args {
        for (key, value) in object {
            put(&mut entries, &snake(key), integral(value.clone()));
        }
    }
    for (from, into) in aliases {
        if entries.iter().any(|(key, _)| key == into) {
            continue;
        }
        if let Some((_, value)) = entries.iter().find(|(key, _)| key == from).cloned() {
            put(&mut entries, into, value);
        }
    }
    for (key, value) in defaults {
        if !entries.iter().any(|(existing, _)| existing == key) {
            entries.push(((*key).to_string(), value.clone()));
        }
    }
    entries
}

/// 📝️ Moves the merged control `value` into the JSON-text `value_json` field the reducers re-parse.
pub(super) fn value_json(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    if !entries.iter().any(|(key, _)| key == "value_json") {
        if let Some((_, value)) = entries.iter().find(|(key, _)| key == "value" || key == "pressed").cloned() {
            put(&mut entries, "value_json", DslValue::String(semio_framework_pack_json::to_json_string(&value)));
        }
    }
    entries.retain(|(key, _)| key != "value" && key != "pressed");
    entries
}

/// 🫳️ A layer row dropped on another one is the `move` op: `targetId` names the row the pointer released on, `dropPosition`
/// the edge, and `value` becomes the index the dragged layer ends up at.
fn layer_drop(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    let find = |name: &str| entries.iter().find(|(key, _)| key == name).map(|(_, value)| value);
    if !matches!(find("op"), Some(DslValue::String(op)) if op == "drop") {
        return entries;
    }
    let from = match find("index") {
        Some(DslValue::Number(number)) => number.as_u64(),
        _ => None,
    };
    let target = match find("target_id") {
        Some(DslValue::String(row)) => row.rsplit(':').next().and_then(|index| index.parse::<u64>().ok()),
        _ => None,
    };
    let after = matches!(find("drop_position"), Some(DslValue::String(position)) if position == "after");
    if let (Some(from), Some(target)) = (from, target) {
        let gap = target + u64::from(after);
        put(&mut entries, "value", DslValue::Number(semio_framework_value::Number::UInt(if gap > from { gap - 1 } else { gap })));
        put(&mut entries, "op", DslValue::String("move".into()));
    }
    entries.retain(|(key, _)| key != "target_id" && key != "drop_position");
    entries
}

/// 🎚️ Moves a control's `value` into the field its `field` argument names.
fn keyed(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    let field = entries.iter().find(|(key, _)| key == "field").and_then(|(_, value)| match value {
        DslValue::String(name) => Some(snake(name)),
        _ => None,
    });
    let value = entries.iter().find(|(key, _)| key == "value").map(|(_, value)| value.clone());
    if let (Some(field), Some(value)) = (field, value) {
        put(&mut entries, &field, value);
    }
    entries.retain(|(key, _)| key != "field" && key != "value");
    entries
}

/// 📝️ Prints a control value into a `String` field (`"0.5"`, `"true"`, or the text itself).
fn text_value(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    if let Some(slot) = entries.iter_mut().find(|(key, _)| key == "value") {
        slot.1 = match slot.1.clone() {
            DslValue::String(text) => DslValue::String(text),
            DslValue::Null => DslValue::String(String::new()),
            other => DslValue::String(semio_framework_pack_json::to_json_string(&other)),
        };
    }
    entries
}

/// 📷️ Accepts `{position, target, fov}`, the World3d host's `{windowId, camera: {position, target, zoom, up}}` or the UV
/// canvas's `{camera: {x, y, zoom}}`, which becomes `plane`.
pub(super) fn camera(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    if let Some((_, DslValue::Object(pose))) = entries.iter().find(|(key, _)| key == "camera").cloned() {
        let flat: Vec<DslValue> = ["x", "y", "zoom"].into_iter().filter_map(|axis| pose.iter().find(|(key, _)| key.as_str() == axis).and_then(|(_, value)| float_of(value)).map(float)).collect();
        if flat.len() == 3 {
            entries.push(("plane".to_string(), DslValue::Array(flat)));
        }
        for (key, value) in pose {
            if matches!(key.as_str(), "position" | "target" | "fov") && !entries.iter().any(|(existing, _)| existing == &key) {
                entries.push((key, value));
            }
        }
    }
    entries.retain(|(key, _)| matches!(key.as_str(), "position" | "target" | "fov" | "plane"));
    let float = |value: &DslValue| match value {
        DslValue::Number(semio_framework_value::Number::Float(v)) => DslValue::Number(semio_framework_value::Number::Float(*v)),
        DslValue::Number(semio_framework_value::Number::UInt(v)) => DslValue::Number(semio_framework_value::Number::Float(*v as f64)),
        DslValue::Number(semio_framework_value::Number::Int(v)) => DslValue::Number(semio_framework_value::Number::Float(*v as f64)),
        other => other.clone(),
    };
    for key in ["position", "target"] {
        if let Some(slot) = entries.iter_mut().find(|(existing, _)| existing == key) {
            if let DslValue::Array(items) = &slot.1 {
                slot.1 = DslValue::Array(items.iter().map(float).collect());
            }
        }
    }
    if let Some(slot) = entries.iter_mut().find(|(existing, _)| existing == "fov") {
        slot.1 = float(&slot.1);
    } else {
        entries.push(("fov".into(), DslValue::Number(semio_framework_value::Number::Float(50.0))));
    }
    entries
}

/// 🧲️ The World3d gumball sends `{mode, ids}` naming the host's own selection (string target ids);
/// the reducers read the live mesh-domain selection instead, so both are dropped.
fn gumball(entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> { entries }

/// 🖱️ The canvas host states screen points beside world points; the lowpoly UV canvas reads world units only.
fn canvas(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    for (world, field) in [("world_x", "x"), ("world_y", "y"), ("world_samples", "samples")] {
        if let Some((_, value)) = entries.iter().find(|(key, _)| key == world).cloned() {
            put(&mut entries, field, value);
        }
    }
    entries
}

fn float_of(value: &DslValue) -> Option<f64> {
    match value {
        DslValue::Number(semio_framework_value::Number::Float(v)) => Some(*v),
        DslValue::Number(semio_framework_value::Number::UInt(v)) => Some(*v as f64),
        DslValue::Number(semio_framework_value::Number::Int(v)) => Some(*v as f64),
        _ => None,
    }
}

fn float(value: f64) -> DslValue {
    DslValue::Number(semio_framework_value::Number::Float(value))
}

/// 🧭️ The host states its gumball deltas in view space; the commands take document space
/// ([`semio_s_artifact_lowpoly_lowpoly_model::axes`]).
fn document_axes(mut entries: Vec<(String, DslValue)>, keys: [&str; 3], convert: fn([f64; 3]) -> [f64; 3]) -> Vec<(String, DslValue)> {
    let view = keys.map(|key| entries.iter().find(|(existing, _)| existing == key).and_then(|(_, value)| float_of(value)));
    if let [Some(x), Some(y), Some(z)] = view {
        for (key, value) in keys.into_iter().zip(convert([x, y, z])) {
            put(&mut entries, key, float(value));
        }
    }
    entries
}

/// 🧮️ Converts view-space scale factors and their optional frame to document axes.
fn document_scale(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    use semio_s_artifact_lowpoly_lowpoly_model::axes::{from_view, scale_from_view};
    if let Some((_, DslValue::Array(items))) = entries.iter_mut().find(|(key, _)| key == "scale_frame") {
        if let [x, y, z, w] = items.as_mut_slice() {
            if let [Some(qx), Some(qy), Some(qz), Some(qw)] = [float_of(x), float_of(y), float_of(z), float_of(w)] {
                let [qx, qy, qz] = from_view([qx, qy, qz]);
                [*x, *y, *z, *w] = [float(qx), float(qy), float(qz), float(qw)];
            }
        }
    }
    document_axes(entries, ["sx", "sy", "sz"], scale_from_view)
}

/// 🖱️ The World3d engagement pointer: its view-space position and grid modifiers, every number a float.
fn engagement_pointer(mut entries: Vec<(String, DslValue)>) -> Vec<(String, DslValue)> {
    entries.retain(|(key, _)| matches!(key.as_str(), "position" | "units_per_pixel" | "shift_key" | "ctrl_key"));
    for (key, value) in &mut entries {
        match value {
            DslValue::Array(items) if key == "position" => *items = items.iter().map(|item| float(float_of(item).unwrap_or_default())).collect(),
            _ if key == "units_per_pixel" => *value = float(float_of(value).unwrap_or_default()),
            _ => {}
        }
    }
    entries
}

fn decode<T: semio_framework_value::FromValue>(action: &str, entries: Vec<(String, DslValue)>) -> Result<T, Fault> {
    T::from_value(DslValue::Object(entries)).map_err(|error| Fault::new(FaultOrigin::App, FaultCode::new("app.command.invalid-args"), format!("lowpoly action '{action}' arguments do not decode: {error}")))
}

pub fn command_from_action(action: &str, args: Option<&DslValue>) -> Result<LowpolyCommand, Fault> {
    const OBJECT: &[(&str, &str)] = &[("id", "object_id"), ("value", "object_id")];
    let plain = || fold(args, &[], &[]);
    let none = || Vec::new();
    let zero = || DslValue::Number(semio_framework_value::Number::Float(0.0));
    Ok(match action {
        "addPrimitive" => LowpolyCommand::AddPrimitive(decode(action, fold(args, &[("value", "kind")], &[]))?),
        "patchObject" => LowpolyCommand::PatchObject(decode(action, value_json(fold(args, &[("id", "object_id")], &[])))?),
        "extrude" => LowpolyCommand::Extrude(decode(action, fold(args, &[("value", "extrude_distance"), ("distance", "extrude_distance")], &[]))?),
        "inset" => LowpolyCommand::Inset(decode(action, fold(args, &[("value", "inset_amount"), ("amount", "inset_amount")], &[]))?),
        "bevel" => LowpolyCommand::Bevel(decode(action, fold(args, &[("value", "bevel_amount"), ("amount", "bevel_amount"), ("segments", "bevel_segments")], &[]))?),
        "loopCut" => LowpolyCommand::LoopCut(decode(action, fold(args, &[("value", "loop_cuts"), ("cuts", "loop_cuts")], &[]))?),
        "subdivide" => LowpolyCommand::Subdivide(decode(action, none())?),
        "triangulate" => LowpolyCommand::Triangulate(decode(action, none())?),
        "mirror" => LowpolyCommand::Mirror(decode(action, fold(args, &[("value", "axis")], &[]))?),
        "decimate" => LowpolyCommand::Decimate(decode(action, fold(args, &[("value", "decimate_ratio"), ("ratio", "decimate_ratio")], &[]))?),
        "flipFaces" => LowpolyCommand::FlipFaces(decode(action, fold(args, &[("ids", "face_ids"), ("objectId", "object_id"), ("meshRevision", "mesh_revision")], &[("face_ids", DslValue::Array(Vec::new()))]))?),
        "merge" => LowpolyCommand::Merge(decode(action, none())?),
        "dissolve" => LowpolyCommand::Dissolve(decode(action, none())?),
        "snap" => LowpolyCommand::Snap(decode(action, none())?),
        "toggleSmooth" => LowpolyCommand::ToggleSmooth(decode(action, none())?),
        "unwrapActive" => LowpolyCommand::UnwrapActive(decode(action, none())?),
        "markUvSeam" => LowpolyCommand::MarkUvSeam(decode(action, fold(args, &[("value", "seam")], &[]))?),
        "clearSeam" => LowpolyCommand::ClearSeam(decode(action, none())?),
        "translateSelection" => LowpolyCommand::TranslateSelection(decode(action, document_axes(gumball(fold(args, &[("x", "dx"), ("y", "dy"), ("z", "dz")], &[("dx", zero()), ("dy", zero()), ("dz", zero())])), ["dx", "dy", "dz"], semio_s_artifact_lowpoly_lowpoly_model::axes::from_view))?),
        "rotateSelection" => LowpolyCommand::RotateSelection(decode(action, document_axes(gumball(fold(args, &[], &[("ax", zero()), ("ay", zero()), ("az", float(1.0)), ("angle", zero())])), ["ax", "ay", "az"], semio_s_artifact_lowpoly_lowpoly_model::axes::from_view))?),
        "scaleSelection" => LowpolyCommand::ScaleSelection(decode(action, document_scale(fold(args, &[("x", "sx"), ("y", "sy"), ("z", "sz")], &[("sx", float(1.0)), ("sy", float(1.0)), ("sz", float(1.0))])))?),
        "addPaintLayer" => LowpolyCommand::AddPaintLayer(decode(action, plain())?),
        "paintLayer" => LowpolyCommand::PaintLayer(decode(action, value_json(layer_drop(fold(args, &[("layer_index", "index")], &[]))))?),
        "paintColor" => LowpolyCommand::PaintColor(decode(action, plain())?),
        "resizePaintTexture" => LowpolyCommand::ResizePaintTexture(decode(action, plain())?),
        "exportPaintTexture" => LowpolyCommand::ExportPaintTexture(decode(action, plain())?),
        "loadPaintTextureRequest" => LowpolyCommand::LoadPaintTextureRequest(decode(action, none())?),
        "importPaintTexture" => LowpolyCommand::ImportPaintTexture(decode(action, fold(args, &[("filename", "name"), ("contents", "payload")], &[]))?),
        "paintFill" => LowpolyCommand::PaintFill(decode(action, plain())?),
        "fillBucket" => LowpolyCommand::FillBucket(decode(action, plain())?),
        "importSnapshotJson" => LowpolyCommand::ImportSnapshotJson(decode(action, fold(args, &[("value", "json")], &[]))?),
        "replaceSnapshotJson" => LowpolyCommand::ReplaceSnapshotJson(decode(action, fold(args, &[("value", "json")], &[]))?),
        "exportMesh" => LowpolyCommand::ExportMesh(decode(action, fold(args, &[("value", "format")], &[("format", DslValue::String("glb".into()))]))?),
        "loadMeshRequest" => LowpolyCommand::LoadMeshRequest(decode(action, fold(args, &[("value", "mode")], &[]))?),
        "importMeshFile" => LowpolyCommand::ImportMeshFile(decode(action, fold(args, &[("filename", "name"), ("contents", "payload")], &[]))?),
        "updatePrimitive" => LowpolyCommand::UpdatePrimitive(decode(action, keyed(plain()))?),
        "knife" => LowpolyCommand::Knife(decode(action, none())?),
        "knifePath" => LowpolyCommand::KnifePath(decode(action, fold(args, &[], &[("points", DslValue::Array(Vec::new()))]))?),
        "fillHoles" => LowpolyCommand::FillHoles(decode(action, none())?),
        "bridge" => LowpolyCommand::Bridge(decode(action, none())?),
        "recalculateNormals" => LowpolyCommand::RecalculateNormals(decode(action, none())?),
        "selectNone" => LowpolyCommand::SelectNone(decode(action, none())?),
        "selectInvert" => LowpolyCommand::SelectInvert(decode(action, none())?),
        "selectGrow" => LowpolyCommand::SelectGrow(decode(action, none())?),
        "selectShrink" => LowpolyCommand::SelectShrink(decode(action, none())?),
        "selectLoop" => LowpolyCommand::SelectLoop(decode(action, none())?),
        "selectRing" => LowpolyCommand::SelectRing(decode(action, none())?),
        "selectLinked" => LowpolyCommand::SelectLinked(decode(action, none())?),
        "selectSimilar" => LowpolyCommand::SelectSimilar(decode(action, none())?),
        "toggleObjectHidden" => LowpolyCommand::ToggleObjectHidden(decode(action, fold(args, OBJECT, &[]))?),
        "toggleObjectLocked" => LowpolyCommand::ToggleObjectLocked(decode(action, fold(args, OBJECT, &[]))?),
        "moveObjectOrder" => LowpolyCommand::MoveObjectOrder(decode(action, fold(args, &[("id", "object_id")], &[]))?),
        "isolateSelection" => LowpolyCommand::IsolateSelection(decode(action, none())?),
        "showAllObjects" => LowpolyCommand::ShowAllObjects(decode(action, none())?),
        "groupObjects" => LowpolyCommand::GroupObjects(decode(action, plain())?),
        "ungroupObjects" => LowpolyCommand::UngroupObjects(decode(action, fold(args, &[("id", "group_id")], &[]))?),
        "renameGroup" => LowpolyCommand::RenameGroup(decode(action, fold(args, &[("id", "group_id")], &[]))?),
        "selectGroup" => LowpolyCommand::SelectGroup(decode(action, fold(args, &[("id", "group_id")], &[]))?),
        "joinObjects" => LowpolyCommand::JoinObjects(decode(action, none())?),
        "separateSelection" => LowpolyCommand::SeparateSelection(decode(action, none())?),
        "setObjectOrigin" => LowpolyCommand::SetObjectOrigin(decode(action, fold(args, &[("value", "to")], &[]))?),
        "applyTransform" => LowpolyCommand::ApplyTransform(decode(action, none())?),
        "setObjectTransform" => LowpolyCommand::SetObjectTransform(decode(action, fold(args, &[("id", "object_id")], &[]))?),
        "alignObjects" => LowpolyCommand::AlignObjects(decode(action, plain())?),
        "distributeObjects" => LowpolyCommand::DistributeObjects(decode(action, plain())?),
        "deleteSelection" => LowpolyCommand::DeleteSelection(decode(action, none())?),
        "duplicateObject" => LowpolyCommand::DuplicateObject(decode(action, fold(args, OBJECT, &[]))?),
        "engagementSubmit" => LowpolyCommand::EngagementSubmit(decode(action, text_value(fold(args, &[("text", "value"), ("input", "value")], &[])))?),
        "setActiveObject" => LowpolyCommand::SetActiveObject(decode(action, fold(args, OBJECT, &[]))?),
        "setActivePaintLayer" => LowpolyCommand::SetActivePaintLayer(decode(action, fold(args, &[("index", "layer_index"), ("value", "layer_index")], &[]))?),
        "setUtilityParam" => LowpolyCommand::SetUtilityParam(decode(action, value_json(plain()))?),
        "engagementInput" => LowpolyCommand::EngagementInput(decode(action, text_value(fold(args, &[("text", "value"), ("input", "value")], &[("value", DslValue::String(String::new()))])))?),
        "toggleShowEdges" => LowpolyCommand::ToggleShowEdges(decode(action, none())?),
        "toggleSun" => LowpolyCommand::ToggleSun(decode(action, none())?),
        "setSunAzimuth" => LowpolyCommand::SetSunAzimuth(decode(action, fold(args, &[], &[("value", zero())]))?),
        "setSunElevation" => LowpolyCommand::SetSunElevation(decode(action, fold(args, &[], &[("value", zero())]))?),
        "setSunIntensity" => LowpolyCommand::SetSunIntensity(decode(action, fold(args, &[], &[("value", zero())]))?),
        "startOperation" => LowpolyCommand::StartOperation(decode(action, fold(args, &[], &[]))?),
        "updateOperation" => {
            let entries = fold(args, &[], &[]);
            let fielded = entries.iter().any(|(key, _)| key == "field");
            LowpolyCommand::UpdateOperation(decode(action, if fielded { keyed(entries) } else { entries })?)
        }
        "confirmOperation" => LowpolyCommand::ConfirmOperation(decode(action, none())?),
        "cancelOperation" => LowpolyCommand::CancelOperation(decode(action, none())?),
        "repeatOperation" => LowpolyCommand::RepeatOperation(decode(action, none())?),
        "toggleSnapping" => LowpolyCommand::ToggleSnapping(decode(action, none())?),
        "cameraView" => LowpolyCommand::CameraView(decode(action, fold(args, &[("value", "view")], &[]))?),
        "frameCamera" => LowpolyCommand::FrameCamera(decode(action, fold(args, &[("value", "scope")], &[]))?),
        "adjustOperation" => LowpolyCommand::AdjustOperation(decode(action, none())?),
        "canvasEscape" => LowpolyCommand::CanvasEscape(decode(action, none())?),
        "worldPointerDown" => LowpolyCommand::WorldPointerDown(decode(action, engagement_pointer(fold(args, &[], &[])))?),
        "worldPointerMove" => LowpolyCommand::WorldPointerMove(decode(action, engagement_pointer(fold(args, &[], &[])))?),
        "worldPointerUp" => LowpolyCommand::WorldPointerUp(decode(action, engagement_pointer(fold(args, &[], &[])))?),
        "worldPointerCancel" => LowpolyCommand::WorldPointerCancel(decode(action, none())?),
        "setCamera" => LowpolyCommand::SetCamera(decode(action, camera(plain()))?),
        "paintSample" => LowpolyCommand::PaintSample(decode(action, plain())?),
        "paintStroke" => LowpolyCommand::PaintStroke(decode(action, plain())?),
        "paintAt" => LowpolyCommand::PaintAt(decode(action, plain())?),
        "canvasPointerDown" => LowpolyCommand::CanvasPointerDown(decode(action, canvas(plain()))?),
        "canvasPointerMove" => LowpolyCommand::CanvasPointerMove(decode(action, canvas(plain()))?),
        "canvasPointerUp" => LowpolyCommand::CanvasPointerUp(decode(action, canvas(plain()))?),
        "packUvIslands" => LowpolyCommand::PackUvIslands(decode(action, none())?),
        "averageUvScale" => LowpolyCommand::AverageUvScale(decode(action, none())?),
        "projectUv" => LowpolyCommand::ProjectUv(decode(action, fold(args, &[("value", "kind")], &[]))?),
        "seamByAngle" => LowpolyCommand::SeamByAngle(decode(action, fold(args, &[("value", "angle")], &[]))?),
        "transformUv" => LowpolyCommand::TransformUv(decode(action, plain())?),
        "snapUv" => LowpolyCommand::SnapUv(decode(action, none())?),
        "alignUv" => LowpolyCommand::AlignUv(decode(action, fold(args, &[("value", "edge")], &[]))?),
        "distributeUv" => LowpolyCommand::DistributeUv(decode(action, fold(args, &[("value", "axis")], &[]))?),
        _ => return Err(Fault::new(FaultOrigin::App, FaultCode::new("app.command.unsupported"), format!("the lowpoly editor has no command for action '{action}'"))),
    })
}
//#endregion 🔖️ActionBridge

#[cfg(test)]
mod gumball_capture_tests {
    use super::*;

    #[test]
    fn action_bridge_retains_explicit_gesture_identity() {
        let args = semio_framework_value::DslValue::from(&serde_json::json!({ "mode": "vertex", "ids": ["lowpoly-document.a.vertex.0"], "dx": 1.0, "dy": 0.0, "dz": 0.0 }));
        let LowpolyCommand::TranslateSelection(payload) = command_from_action("translateSelection", Some(&args)).unwrap() else { panic!("wrong command") };
        assert_eq!(payload.mode.as_deref(), Some("vertex"));
        assert_eq!(payload.ids, Some(vec!["lowpoly-document.a.vertex.0".into()]));
    }
}
