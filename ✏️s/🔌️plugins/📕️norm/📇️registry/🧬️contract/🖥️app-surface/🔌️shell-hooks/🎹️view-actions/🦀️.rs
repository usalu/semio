//! 🎹️ Canonical shortcut and touch routes into view actions.

use crate::*;
use semio_framework_value::DslValue;
use crate::accessibility::focus_order::{shortcut_action_id, ShortcutAction};

const STEP_ACTIONS: [(ShortcutAction, &str, f64); 6] = [
    (ShortcutAction::NextCheck, VIEW_ACTION_STEP_CHECK, 1.0),
    (ShortcutAction::PreviousCheck, VIEW_ACTION_STEP_CHECK, -1.0),
    (ShortcutAction::NextGoverningCheck, VIEW_ACTION_STEP_GOVERNING, 1.0),
    (ShortcutAction::PreviousGoverningCheck, VIEW_ACTION_STEP_GOVERNING, -1.0),
    (ShortcutAction::NextCombination, VIEW_ACTION_STEP_COMBINATION, 1.0),
    (ShortcutAction::PreviousCombination, VIEW_ACTION_STEP_COMBINATION, -1.0),
];

const CAMERA_ACTIONS: [(ShortcutAction, &str, f64); 11] = [
    (ShortcutAction::OrbitLeft, VIEW_ACTION_ORBIT_YAW, -15.0),
    (ShortcutAction::OrbitRight, VIEW_ACTION_ORBIT_YAW, 15.0),
    (ShortcutAction::OrbitUp, VIEW_ACTION_ORBIT_PITCH, 10.0),
    (ShortcutAction::OrbitDown, VIEW_ACTION_ORBIT_PITCH, -10.0),
    (ShortcutAction::PanLeft, VIEW_ACTION_PAN_X, -0.1),
    (ShortcutAction::PanRight, VIEW_ACTION_PAN_X, 0.1),
    (ShortcutAction::PanUp, VIEW_ACTION_PAN_Y, 0.1),
    (ShortcutAction::PanDown, VIEW_ACTION_PAN_Y, -0.1),
    (ShortcutAction::ZoomIn, VIEW_ACTION_ZOOM, 1.25),
    (ShortcutAction::ZoomOut, VIEW_ACTION_ZOOM, 0.8),
    (ShortcutAction::ResetView, VIEW_ACTION_RESET, 0.0),
];

/// 🎹️ The `viewportAct` action and direction (`1` forward, `-1` backward) of a shortcut action id (`norm.shortcut.next-check`); `None` for every other action.
pub fn shortcut_view_act(action_id: &str) -> Option<(&'static str, f64)> {
    STEP_ACTIONS.iter().find(|(action, _, _)| shortcut_action_id(action) == action_id).map(|(_, act, direction)| (*act, *direction))
}

/// 👁️ The 3D viewport window kind of a read-only viewer: [`viewport_window_definition`] offering only the shortcut verbs a viewer handles.
pub fn view_viewport_window_definition(variant: &str, label: semio_ui_locale::LocalizedLabel, body_key: &str, icon_id: &str) -> semio_plugin::WindowKindDefinition {
    let editing = viewport_window_definition(variant, label, body_key, icon_id);
    semio_plugin::WindowKindDefinition { actions: editing.actions.iter().filter(|action| shortcut_view_act(&action.id).is_some()).cloned().collect(), ..editing }
}

/// 🖐️ The `viewportAct` action and number of a touch action id (`norm.touch.menu-open` opens the Edit menu, `norm.touch.menu-close` closes it, `norm.touch.frame-selection` toggles the framed camera) and of every stepping shortcut action id; `None` for every other action. The command bridge resolves its `other` ids through this one table.
pub fn view_act_of(action_id: &str) -> Option<(&'static str, f64)> {
    let camera = || CAMERA_ACTIONS.iter().find(|(action, _, _)| shortcut_action_id(action) == action_id).map(|(_, act, number)| (*act, *number));
    shortcut_view_act(action_id).or_else(camera).or(match action_id {
        TOUCH_MENU_OPEN => Some((VIEW_ACTION_MENU, 1.0)),
        TOUCH_MENU_CLOSE => Some((VIEW_ACTION_MENU, 0.0)),
        TOUCH_FRAME_SELECTION => Some((VIEW_ACTION_FRAME, 1.0)),
        _ => None,
    })
}


/// 🚏️ One `viewportAct` payload: the view action with its text and number argument.
pub type ViewCall = (String, Option<String>, Option<f64>);

/// 🚏️ The view call an app action stands for: `viewportAct` itself, every camera, display and playback action of the viewport window with its named argument, and every touch, stepping and camera shortcut id. `None` for an action that is no view action, an error for arguments the view cannot take.
pub fn view_action_call(action_id: &str, args: Option<&DslValue>) -> Option<Result<ViewCall, String>> {
    let text = |name: &str| args.and_then(|args| args.get(name)).and_then(DslValue::as_str).map(str::to_owned);
    let number = |name: &str| args.and_then(|args| args.get(name)).and_then(DslValue::as_f64);
    let call = |act: &str, text: Option<String>, number: Option<f64>| (act.to_owned(), text, number);
    let axis = |first: (&str, &'static str), second: (&str, &'static str)| match text("axis") {
        Some(axis) if axis == first.0 => first.1,
        Some(axis) if axis == second.0 => second.1,
        _ => "",
    };
    let (act, text_arg, number_arg) = match action_id {
        "viewportAct" => call(&text("action").unwrap_or_default(), text("text"), number("number")),
        "viewportSetCamera" => call(VIEW_ACTION_CAMERA, text("preset"), None),
        "viewportOrbit" => call(axis(("yaw", VIEW_ACTION_ORBIT_YAW), ("pitch", VIEW_ACTION_ORBIT_PITCH)), None, number("degrees")),
        "viewportPan" => call(axis(("horizontal", VIEW_ACTION_PAN_X), ("vertical", VIEW_ACTION_PAN_Y)), None, number("amount")),
        "viewportZoom" => call(VIEW_ACTION_ZOOM, None, number("factor")),
        "viewportResetView" => call(VIEW_ACTION_RESET, None, None),
        "viewportFrame" => call(VIEW_ACTION_FRAME_TARGET, text("target"), None),
        "viewportToggleLayer" => call(VIEW_ACTION_LAYER, text("layer"), None),
        "viewportSetColourMap" => call(VIEW_ACTION_COLOUR_MAP, text("ramp"), None),
        "viewportSetSection" => call(VIEW_ACTION_SECTION, None, number("offset")),
        "viewportSetDeformationScale" => call(VIEW_ACTION_DEFORMATION, None, number("scale")),
        "viewportSetLoadCase" => call(VIEW_ACTION_LOAD_CASE, text("loadCase").or_else(|| number("loadCase").map(|item| item.to_string())), None),
        "viewportSetActiveField" => call(VIEW_ACTION_FIELD, text("field"), None),
        "viewportSelectTrack" => call(VIEW_ACTION_TRACK, text("track"), None),
        "viewportSeek" => call(VIEW_ACTION_SEEK, None, number("value")),
        "viewportTogglePlay" => call(VIEW_ACTION_TOGGLE, None, None),
        "viewportStep" => call(VIEW_ACTION_STEP, None, number("direction")),
        "viewportSetPlaybackSpeed" => call(VIEW_ACTION_SPEED, None, number("speed")),
        other => {
            let (act, number) = view_act_of(other)?;
            call(act, None, Some(number))
        }
    };
    Some(match view_event(&act, text_arg.as_deref(), number_arg) {
        Some(_) => Ok((act, text_arg, number_arg)),
        None => Err(format!("the arguments of '{action_id}' name no view change")),
    })
}
