//! 🔀️ Block 3D play app — world window option: the single-pick representation quick-select.

use semio_s_artifact_block_3d_model::Block3dSnapshot;
use semio_s_artifact_block_3d_editor_config::{block3d_window_view, Block3dConfig};
use semio_s_artifact_block_3d_editor_terminology::Block3dLabels;
use semio_plugin::{MeasureSelectItem, WindowMeasure};

pub fn measure(definition: &Block3dSnapshot, config: &Block3dConfig, window_id: &str, labels: &Block3dLabels) -> WindowMeasure {
    let view = block3d_window_view(config, window_id);
    let mut quick_items = vec![MeasureSelectItem { id: "all".into(), value: "all".into(), label: labels.show_all.as_str().to_string() }];
    quick_items.extend(definition.representations.iter().map(|representation| MeasureSelectItem { id: crate::world::representation_control_value(&representation.id), value: crate::world::representation_control_value(&representation.id), label: representation.name.clone() }));
    let visible = crate::world::visible_representations(definition, &view);
    let quick_value = if visible.len() == definition.representations.len() { "all".into() } else if visible.len() == 1 { crate::world::representation_control_value(&visible[0].id) } else {
        let value = "custom".to_string();
        quick_items.push(MeasureSelectItem { id: value.clone(), value: value.clone(), label: labels.custom_representations.as_str().to_string() });
        value
    };
    WindowMeasure::Select {
        id: "block3d-rep-quick".into(),
        label: Some(labels.representation.as_str().to_string()),
        value: quick_value,
        items: quick_items,
        on_change: crate::block3d_window_action("setWindowRepresentations", Some(semio_framework_value::DslValue::object([("windowId".to_string(), semio_framework_value::DslValue::String(window_id.to_string()))]))),
    }
}
