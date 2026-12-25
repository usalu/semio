//! 🎛️ The engagement rows of the modal operation: its starters and camera actions with their shortcuts while none is open,
//! and the value slider, confirm and cancel of the open one.

use semio_s_artifact_lowpoly_lowpoly_config::LowpolyConfig;
use semio_s_artifact_lowpoly_lowpoly_kit::gumball;
use semio_s_artifact_lowpoly_lowpoly_kit::lowpoly_window_action;
use semio_s_artifact_lowpoly_lowpoly_kit::operation::{LowpolyOperation, MirrorOrigin, OperationKind, LAST_OPERATION_PARAM, MIRROR_OFFSET_RANGE, OPERATION_PARAM};
use semio_s_artifact_lowpoly_lowpoly_kit::running;
use semio_s_artifact_lowpoly_lowpoly_view::{editor::lowpoly::terminology::LowpolyLabels, utility_param_bool, utility_params_value};
use semio_plugin::{WindowEngagement, WindowEngagementControl, WindowEngagementOption, WindowEngagementPossible, WindowEngagementStatus};
use semio_framework_value::DslValue;
use semio_ui_locale::LabelText;

fn text(key: &str, value: &str) -> DslValue {
    DslValue::object([(key.to_string(), DslValue::String(value.to_string()))])
}

fn name(kind: OperationKind, labels: &LowpolyLabels) -> LabelText {
    match kind {
        OperationKind::Extrude => labels.extrude,
        OperationKind::Inset => labels.inset,
        OperationKind::Bevel => labels.bevel,
        OperationKind::LoopCut => labels.loop_cut,
        OperationKind::Mirror => labels.mirror,
        OperationKind::Decimate => labels.decimate,
        OperationKind::Snap => labels.snap,
        OperationKind::Subdivide => labels.subdivide,
        OperationKind::Merge => labels.merge,
    }
}

fn shortcut(kind: OperationKind) -> &'static str {
    match kind {
        OperationKind::Extrude => "e",
        OperationKind::Inset => "i",
        OperationKind::Bevel => "b",
        OperationKind::LoopCut => "c",
        OperationKind::Mirror => "m",
        OperationKind::Decimate => "shift+d",
        OperationKind::Snap => "shift+g",
        OperationKind::Subdivide => "u",
        OperationKind::Merge => "shift+m",
    }
}

fn possible(id: &str, label: LabelText, keys: &str, action: &str, args: Option<DslValue>) -> WindowEngagementPossible {
    WindowEngagementPossible { id: format!("lowpoly.eng.{id}"), label: label.into(), detail: None, shortcut: Some(keys.to_string()), action: Some(lowpoly_window_action(action, args)) }
}

/// 🎛️ `engagement` with the operation rows of `config`.
pub fn applied(mut engagement: WindowEngagement, config: &LowpolyConfig, labels: &LowpolyLabels) -> WindowEngagement {
    let params = utility_params_value(config);
    let mut rows = engagement.possible_engagements.take().unwrap_or_default();
    engagement.session_active = Some(LowpolyOperation::read(&params, OPERATION_PARAM).is_some());
    if let Some(operation) = LowpolyOperation::read(&params, OPERATION_PARAM) {
        let range = operation.kind.range();
        engagement.status = Some(vec![WindowEngagementStatus { id: "lowpoly-status".into(), text: format!("{} · {}", name(operation.kind, labels).as_str(), operation.value) }]);
        engagement.control = Some(WindowEngagementControl::Slider {
            id: Some("lowpoly-operation-value".into()),
            label: Some(name(operation.kind, labels).as_str().to_string()),
            value: operation.value,
            min: range.minimum,
            max: range.maximum,
            step: Some(range.step),
            unit: None,
            disabled: None,
            on_change: Some(lowpoly_window_action("updateOperation", None)),
            on_commit: None,
        });
        if operation.kind.has_segments() {
            let mut options = engagement.options.take().unwrap_or_default();
            for (id, label, segments) in [("fewer-segments", labels.fewer_segments, operation.segments.saturating_sub(1)), ("more-segments", labels.more_segments, operation.segments + 1)] {
                options.push(WindowEngagementOption {
                    id: format!("lowpoly.opt.{id}"),
                    label: Some(label.into()),
                    icon_id: None,
                    pressed: None,
                    disabled: None,
                    action: Some(lowpoly_window_action("updateOperation", Some(DslValue::object([("segments".to_string(), DslValue::float(f64::from(segments.max(1))))])))),
                });
            }
            engagement.options = Some(options);
        }
        if operation.kind == OperationKind::Mirror {
            engagement.controls.get_or_insert_with(Vec::new).push(WindowEngagementControl::Slider {
                id: Some("lowpoly-mirror-offset".into()),
                label: Some(labels.mirror_offset.as_str().to_string()),
                value: operation.mirror.offset,
                min: MIRROR_OFFSET_RANGE.minimum,
                max: MIRROR_OFFSET_RANGE.maximum,
                step: Some(MIRROR_OFFSET_RANGE.step),
                unit: None,
                disabled: None,
                on_change: Some(lowpoly_window_action("updateOperation", Some(text("field", "offset")))),
                on_commit: None,
            });
            let mut options = engagement.options.take().unwrap_or_default();
            for (origin, label) in MirrorOrigin::ALL.into_iter().zip([labels.mirror_object_origin, labels.mirror_selection_centre, labels.mirror_world_origin]) {
                options.push(WindowEngagementOption {
                    id: format!("lowpoly.opt.mirror-{}", origin.id()),
                    label: Some(label.into()),
                    icon_id: Some("crosshair".into()),
                    pressed: Some(operation.mirror.origin == origin),
                    disabled: None,
                    action: Some(lowpoly_window_action("updateOperation", Some(text("origin", origin.id())))),
                });
            }
            engagement.options = Some(options);
        }
        rows = vec![possible("confirm", labels.confirm, "enter", "confirmOperation", None), possible("cancel", labels.cancel, "escape", "canvasEscape", None)];
    } else {
        if let Some((operation_id, generation)) = running::newest() {
            engagement.session_active = Some(true);
            let target = DslValue::object([("operationId".to_string(), DslValue::String(format!("{operation_id:016x}"))), ("generation".to_string(), DslValue::String(format!("{generation:016x}")))]);
            rows.push(possible("cancel-job", labels.cancel, "escape", "cancelTypedOperation", Some(target)));
        }
        for kind in OperationKind::ALL {
            rows.push(possible(kind.id(), name(kind, labels), shortcut(kind), "startOperation", Some(text("kind", kind.id()))));
        }
        if LowpolyOperation::read(&params, LAST_OPERATION_PARAM).is_some() {
            rows.push(possible("repeat", labels.repeat_last, "shift+r", "repeatOperation", None));
            rows.push(possible("adjust", labels.adjust_last, "f9", "adjustOperation", None));
        }
    }
    rows.push(possible("frame-selection", labels.frame_selection, "f", "frameCamera", Some(text("scope", "selection"))));
    rows.push(possible("frame-all", labels.frame_all, "shift+f", "frameCamera", Some(text("scope", "all"))));
    rows.push(possible("projection", labels.toggle_projection, "alt+5", "cameraView", Some(text("view", "toggleProjection"))));
    engagement.possible_engagements = Some(rows);
    let mut options = engagement.options.take().unwrap_or_default();
    options.push(WindowEngagementOption { id: "lowpoly.opt.snap-drag".into(), label: Some(labels.snap_drag.into()), icon_id: Some("magnet".into()), pressed: Some(utility_param_bool(&params, "snapDrag", false)), disabled: None, action: Some(lowpoly_window_action("toggleSnapping", None)) });
    let lasso = params.get("marqueeMethod").and_then(|value| value.as_str()) == Some("lasso");
    let method = DslValue::object([("key".to_string(), DslValue::String("marqueeMethod".to_string())), ("value".to_string(), DslValue::String(if lasso { "rectangle" } else { "lasso" }.to_string()))]);
    options.push(WindowEngagementOption { id: "lowpoly.opt.lasso".into(), label: Some(labels.lasso_select.into()), icon_id: Some("lasso".into()), pressed: Some(lasso), disabled: None, action: Some(lowpoly_window_action("setUtilityParam", Some(method))) });
    let shown = params.get("shading").and_then(|value| value.as_str()).unwrap_or("textured");
    for (word, label, icon) in [("textured", labels.textured, "image"), ("solid", labels.solid, "box"), ("wireframe", labels.wireframe, "grid-3x3"), ("xray", labels.xray, "scan"), ("orientation", labels.face_orientation, "contrast")] {
        let chosen = DslValue::object([("key".to_string(), DslValue::String("shading".to_string())), ("value".to_string(), DslValue::String(word.to_string()))]);
        options.push(WindowEngagementOption { id: format!("lowpoly.opt.shading-{word}"), label: Some(label.into()), icon_id: Some(icon.into()), pressed: Some(shown == word), disabled: None, action: Some(lowpoly_window_action("setUtilityParam", Some(chosen))) });
    }
    let orientation = params.get(gumball::ORIENTATION_PARAM).and_then(|value| value.as_str()).unwrap_or("global");
    for (word, label) in gumball::ORIENTATIONS.into_iter().zip([labels.global_axes, labels.local_axes, labels.normal_axes]) {
        options.push(choice("axes", gumball::ORIENTATION_PARAM, word, label, "axis-3d", orientation == word));
    }
    let pivot = params.get(gumball::PIVOT_PARAM).and_then(|value| value.as_str()).unwrap_or("median");
    for (word, label) in gumball::PIVOTS.into_iter().zip([labels.pivot_median, labels.pivot_bounds, labels.pivot_origin, labels.pivot_last, labels.pivot_world]) {
        options.push(choice("pivot", gumball::PIVOT_PARAM, word, label, "crosshair", pivot == word));
    }
    let through = utility_param_bool(&params, gumball::SELECT_THROUGH_PARAM, matches!(shown, "wireframe" | "xray"));
    let chosen = DslValue::object([("key".to_string(), DslValue::String(gumball::SELECT_THROUGH_PARAM.to_string())), ("value".to_string(), DslValue::Bool(!through))]);
    options.push(WindowEngagementOption { id: "lowpoly.opt.select-through".into(), label: Some(labels.select_through.into()), icon_id: Some("layers".into()), pressed: Some(through), disabled: None, action: Some(lowpoly_window_action("setUtilityParam", Some(chosen))) });
    engagement.options = Some(options);
    engagement
}

fn choice(group: &str, key: &str, word: &str, label: LabelText, icon: &str, pressed: bool) -> WindowEngagementOption {
    let chosen = DslValue::object([("key".to_string(), DslValue::String(key.to_string())), ("value".to_string(), DslValue::String(word.to_string()))]);
    WindowEngagementOption { id: format!("lowpoly.opt.{group}-{word}"), label: Some(label.into()), icon_id: Some(icon.into()), pressed: Some(pressed), disabled: None, action: Some(lowpoly_window_action("setUtilityParam", Some(chosen))) }
}
