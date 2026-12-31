use super::*;
use semio_ui_declaration::ui::{NodeGraphNodeRecord, NodeGraphPortRecord};

#[derive(FromValue)]
struct Case { kind: String, port: String, en: String, de: String }

#[test]
fn builtin_output_words_preserve_ids_and_authored_labels() {
    let rows: Vec<Case> = semio_framework_pack_json::from_json_str(include_str!("🔣️ports.json"), semio_framework_pack_json::JsonMemberPolicy::Reject).unwrap();
    for row in rows {
        let widget = match row.kind.as_str() {
            "inputSlider" => Widget::InputSlider { id: "item".into(), label: "Authored".into(), value: 0.0, min: 0.0, max: 1.0, step: 1.0 },
            "inputImage" => Widget::InputImage { id: "item".into(), src: String::new() },
            "inputNote" => Widget::InputNote { id: "item".into(), text: String::new() },
            _ => panic!("unknown fixture kind"),
        };
        let port = NodeGraphPortRecord { id: row.port.clone(), label: Some("Original".into()), ..Default::default() };
        let node = NodeGraphNodeRecord { id: "item".into(), label: Some("Authored".into()), inputs: vec![port.clone()], outputs: vec![port], ..Default::default() };
        for (locale, expected) in [("en", row.en.as_str()), ("de", row.de.as_str()), ("fr", "Original")] {
            let mut scene = vec![node.clone()];
            flow_label_builtin_ports(&mut scene, std::slice::from_ref(&widget), locale);
            assert_eq!(scene[0].outputs[0].label.as_deref(), Some(expected));
            assert_eq!(scene[0].outputs[0].id, row.port);
            assert_eq!(scene[0].inputs[0].label.as_deref(), Some("Original"));
            assert_eq!(scene[0].label.as_deref(), Some("Authored"));
        }
    }
}
