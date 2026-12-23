//! 🎛️ Widget nodes: the input commit action and the input, select, toggle, button, key value, slider, number stepper, ring, icon select and progress nodes. See [`super`].

use super::*;

// #region reconcile
//#region 🌳️DocumentTreeReconcile
/// ⌨️ Resolves the input policy's trigger to the single retained action WGPU dispatches.
fn input_commit_action(record: &UiNodeRecord, props: &ui_contract::InputProps, controller: &str) -> ActionDescriptor {
    let trigger = if matches!(props.commit.as_ref().map(|value| value.as_str()), Some("blur" | "blurDecimalQuad" | "blurRetained" | "blurRetainedBody")) { ui_contract::Trigger::Commit } else { ui_contract::Trigger::Change };
    record_action_or_inert(record, trigger, controller)
}

/// 🎨️ The retained kind of a field: a colour input that commits as `swatch` is one click, not a picker.
fn retained_input_kind(kind: ui_contract::InputKind, commit: Option<&str>) -> String {
    if kind == ui_contract::InputKind::Color && commit == Some("swatch") {
        "colorSwatch".to_string()
    } else {
        input_kind(kind)
    }
}

pub(super) fn input_node(document: &UiDocumentTree, record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Input(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    let published = if props.commit.as_ref().is_none_or(|commit| commit.as_str() != "blurRetainedBody") { Some(props.value.as_str().to_owned()) } else {
        let key = props.value.as_str();
        let bytes = key.strip_prefix("framework.input.value.").and_then(|key| key.split_once('.')).and_then(|(bytes, digest)| {
            (digest.len() == 16 && digest.bytes().all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
                && (bytes.len() == 1 || !bytes.starts_with('0')) && bytes.bytes().all(|byte| byte.is_ascii_digit())).then(|| bytes.parse::<usize>().ok()).flatten()
        });
        bytes.and_then(|bytes| super::record_routing_and_actions::retained_text_body(document, record, key, bytes))
    };
    let mut presence = record_presence(record);
    if published.is_none() { presence.state = UiState::Disabled; }
    UiNode::Input(UiInputNode {
        id: record.key.as_str().to_string(),
        input_kind: retained_input_kind(props.kind, props.commit.as_ref().map(|commit| commit.as_str())),
        value: published.unwrap_or_default(),
        placeholder: optional_contract_label(props.placeholder.as_ref()),
        accessibility_label: optional_contract_label(record.accessibility.label.as_ref()),
        commit: props.commit.as_ref().map(|value| value.as_str().to_string()),
        min: props.min,
        max: props.max,
        step: props.step.or_else(|| props.precision.filter(|_| props.kind == ui_contract::InputKind::Number).map(|precision| 10_f64.powi(-i32::from(precision.min(ui_contract::UI_NUMBER_PRECISION_MAX))) / props.display_factor.unwrap_or(1.0))),
        accept: props.accept.as_ref().map(|value| value.as_str().to_string()),
        max_length: props.max_length,
        max_bytes: props.max_bytes,
        precision: props.precision.filter(|_| props.kind == ui_contract::InputKind::Number),
        snaps: if props.kind == ui_contract::InputKind::Number { props.snaps.iter().copied().collect() } else { Vec::new() },
        display_factor: props.display_factor.filter(|_| props.kind == ui_contract::InputKind::Number),
        limits: props.limits.clone().filter(|_| props.kind == ui_contract::InputKind::Number),
        presentation: props.presentation.as_ref().map(|text| text.as_str().to_string()),
        on_change: input_commit_action(record, props, controller),
        on_submit: record_action(record, ui_contract::Trigger::Submit, controller),
        on_abort: record_action(record, ui_contract::Trigger::Abort, controller),
        on_repeat_last: record_action(record, ui_contract::Trigger::RepeatLast, controller),
        presence,
        menu: menu_ref(record),
    })
}

pub(super) fn select_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Select(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::Select(UiSelectNode {
        appearance: props.appearance,
        id: record.key.as_str().to_string(),
        value: props.value.as_str().to_string(),
        items: props.items.iter().map(|item| UiSelectItem { value: item.value.as_str().to_string(), label: contract_label(&item.label) }).collect(),
        placeholder: optional_contract_label(props.placeholder.as_ref()),
        on_change: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

pub(super) fn toggle_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Toggle(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    let mut presence = record_presence(record);
    presence.selected = props.on;
    UiNode::Toggle(UiToggleNode {
        appearance: props.appearance,
        id: record.key.as_str().to_string(),
        icon_id: icon_name(&props.icon),
        text: optional_contract_label(props.text.as_ref()),
        on_change: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        presence,
        menu: menu_ref(record),
    })
}

pub(super) fn button_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Button(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::Button(UiButtonNode {
        id: Some(record.key.as_str().to_string()),
        icon_id: icon_name(&props.icon),
        label: contract_label(&props.label),
        action: record_action_or_inert(record, ui_contract::Trigger::Activate, controller),
        style: None,
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

pub(super) fn key_value_node(record: &UiNodeRecord) -> UiNode {
    let ui_contract::Component::KeyValueList(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::KeyValue(UiKeyValueNode { entries: props.entries.iter().map(|entry| UiKeyValueEntry { label: contract_label(&entry.label), value: entry.value.as_str().to_string() }).collect(), presence: record_presence(record), menu: menu_ref(record) })
}

pub(super) fn slider_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Slider(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::Slider(UiSliderNode {
        id: record.key.as_str().to_string(),
        value: props.value,
        min: props.min,
        max: props.max,
        step: props.step,
        unit: props.unit.as_ref().map(|value| value.as_str().to_string()),
        snaps: props.snaps.iter().copied().collect(),
        appearance: props.appearance,
        scale: props.scale,
        precision: props.precision,
        display_unit: props.display_unit.as_ref().map(|value| value.as_str().to_string()),
        display_factor: props.display_factor,
        limits: props.limits.clone(),
        on_change: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

pub(super) fn number_stepper_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::NumberStepper(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::NumberStepper(UiNumberStepperNode {
        id: record.key.as_str().to_string(),
        value: props.value,
        step: props.step,
        uniform: props.uniform,
        min: props.min,
        max: props.max,
        precision: props.precision,
        snaps: props.snaps.iter().copied().collect(),
        unit: props.display_unit.as_ref().or(props.unit.as_ref()).map(|value| value.as_str().to_string()),
        display_factor: props.display_factor,
        limits: props.limits.clone(),
        on_absolute: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        on_delta: record_action_or_inert(record, ui_contract::Trigger::Delta, controller),
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

pub(super) fn ring_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::Ring(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::Ring(UiRingNode {
        id: record.key.as_str().to_string(),
        orb_id: props.orb_id.as_str().to_string(),
        t: props.t,
        on_change: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

pub(super) fn icon_select_node(record: &UiNodeRecord, controller: &str) -> UiNode {
    let ui_contract::Component::IconSelect(props) = &record.component else { return UiNode::Separator(UiSeparatorNode { presence: record_presence(record), menu: menu_ref(record) }) };
    UiNode::IconSelect(UiIconSelectNode {
        id: record.key.as_str().to_string(),
        value: props.value.as_str().to_string(),
        uniform: props.uniform,
        classifier_kind: props.classifier_kind.as_str().to_string(),
        on_change: record_action_or_inert(record, ui_contract::Trigger::Change, controller),
        presence: record_presence(record),
        menu: menu_ref(record),
    })
}

/// 📶️ `Component::Progress` → the retained bar; the record key is its identity, exactly like every
/// other leaf control.
pub(super) fn progress_node(record: &UiNodeRecord, props: &ui_contract::ProgressProps, presence: UiPresence, menu: Option<UiMenuRef>) -> UiNode {
    UiNode::Progress(UiProgressNode { id: record.key.as_str().to_string(), completed: props.completed, total: props.total, value_text: contract_label(&props.value_text), presence, menu })
}
//#endregion 🌳️DocumentTreeReconcile
// #endregion reconcile

#[cfg(test)]
mod swatch_tests {
    use super::retained_input_kind;

    #[test]
    fn only_a_colour_input_that_commits_as_swatch_becomes_a_swatch() {
        assert_eq!(retained_input_kind(ui_contract::InputKind::Color, Some("swatch")), "colorSwatch");
        assert_eq!(retained_input_kind(ui_contract::InputKind::Color, None), "color");
        assert_eq!(retained_input_kind(ui_contract::InputKind::Color, Some("blur")), "color");
        assert_eq!(retained_input_kind(ui_contract::InputKind::Text, Some("swatch")), "text");
    }
}
