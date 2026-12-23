use super::*;
use crate::formats::{bilingual_line, ExportSource, EXPORT_FORMATS};
use semio_framework_artifact_flow_flow::{SynapseSpec, Widget};
use semio_os_flow::neural::{channel_output, Atom, ColdRetire, Dictionary, Value};

fn fixture() -> serde_json::Value {
    serde_json::from_str(include_str!("🔣️.json")).unwrap()
}

fn dictionary(value: &serde_json::Value) -> Dictionary {
    value.as_object().unwrap().iter().fold(Dictionary::new(), |out, (key, value)| match value.as_str() {
        Some(text) => out.insert(key.clone(), Value::Atom(Atom::String(text.to_owned()))),
        None => out.insert(key.clone(), Value::Dictionary(dictionary(value))),
    })
}

/// 🖍️ The offered formats written from a drawing.
fn drawing_formats() -> impl Iterator<Item = &'static ExportFormat> {
    EXPORT_FORMATS.iter().filter(|format| matches!(format.source, ExportSource::Drawing(_)))
}

fn graph(wires: &serde_json::Value) -> (FlowHostSnapshot, EvalChannels) {
    let mut snapshot = FlowHostSnapshot::default();
    snapshot.widgets.clear();
    snapshot.synapses.clear();
    let mut channels = EvalChannels::default();
    for (index, wire) in wires.as_array().unwrap().iter().enumerate() {
        let (to, from, port) = (format!("to-{index}"), format!("from-{index}"), wire["fromPort"].as_str().unwrap());
        snapshot.widgets.push(match wire["to"].as_str().unwrap() {
            "output-preview" => Widget::OutputPreview { id: to.clone(), preview: Dictionary::new(), expanded: Default::default() },
            "output-export" => Widget::OutputExport { id: to.clone(), format: "svg".into() },
            _ => Widget::InputNote { id: to.clone(), text: String::new() },
        });
        snapshot.synapses.push(SynapseSpec { id: format!("wire-{index}"), from: from.clone(), to, from_port: port.into(), to_port: String::new() });
        channels.outputs.insert(from, channel_output(port, dictionary(&wire["delivers"])));
    }
    (snapshot, channels)
}

fn retire(snapshot: FlowHostSnapshot, channels: EvalChannels) {
    channels.retire_cold();
    semio_os_flow::FlowHost::from_host_snapshot(snapshot).retire_cold();
}

struct Run {
    file: Noticed<ExportedFile>,
    stages: Vec<&'static str>,
    rendered: Vec<String>,
    turns: usize,
}

fn run(format: &ExportFormat, snapshot: &FlowHostSnapshot, channels: &EvalChannels, scenes: &serde_json::Value) -> Run {
    let mut steps = ExportSteps::default();
    let mut stages = Vec::new();
    let mut rendered = Vec::new();
    for turns in 1..1000 {
        let (stage, preview) = steps.stage(snapshot.synapses.len());
        let words: serde_json::Value = serde_json::from_slice(preview).unwrap();
        assert!(words["en"].is_string() && words["de"].is_string(), "{stage}");
        if stages.last() != Some(&stage) {
            stages.push(stage);
        }
        let turn = steps.turn(format, snapshot, channels, |handle| {
            rendered.push(handle.to_owned());
            scenes[handle].to_string()
        });
        if let Some(file) = turn.expect(format.id) {
            steps.release();
            return Run { file, stages, rendered, turns };
        }
    }
    panic!("{} never finished", format.id);
}

fn close(sample: &serde_json::Value, pixel: [u8; 4], expected: [u8; 4], tolerance: u64, reader: &str) {
    let far = pixel.iter().zip(expected).any(|(ours, theirs)| u64::from(ours.abs_diff(theirs)) > tolerance);
    assert!(!far, "{reader} {}: {pixel:?} against {expected:?}", sample["name"]);
}

/// 🔮️ resvg and hayro (third-party, test-only) read the retained files.
#[test]
fn every_format_steps_through_nested_drawings_and_outside_readers_agree() {
    let fixture = fixture();
    let (snapshot, channels) = graph(&fixture["wires"]);
    let delivered: Vec<String> = serde_json::from_value(fixture["delivered"].clone()).unwrap();
    let [width, height]: [u32; 2] = serde_json::from_value(fixture["page"].clone()).unwrap();
    let tolerance = fixture["tolerance"].as_u64().unwrap();
    for format in drawing_formats() {
        let Run { file, stages, rendered, .. } = run(format, &snapshot, &channels, &fixture["scenes"]);
        assert_eq!(serde_json::to_value(&stages).unwrap(), fixture["stages"], "{}", format.id);
        assert_eq!(rendered, delivered, "{}", format.id);
        let expected: Vec<&str> = fixture["notices"][format.id].as_array().unwrap().iter().map(|code| code.as_str().unwrap()).collect();
        if expected.is_empty() {
            assert!(file.notices.is_empty(), "{} {:?}", format.id, file.notices);
            assert_eq!(bilingual_line(&file.notices), None);
        } else {
            for code in &expected {
                let notice = file.notices.iter().find(|notice| notice.code.0 == *code).unwrap_or_else(|| panic!("{} {code} {:?}", format.id, file.notices));
                assert!(!notice.text.en.is_empty() && !notice.text.de.is_empty());
                let line = bilingual_line(&file.notices).unwrap();
                assert!(line.contains(&notice.text.en) && line.contains(&notice.text.de));
            }
        }
        let bytes = match file.value.encoding {
            Some("base64") => semio_framework_io_base64::base64_standard_decode(&file.value.data).expect("base64"),
            _ => file.value.data.into_bytes(),
        };
        let pixmap = match format.id {
            "svg" => {
                let tree = resvg::usvg::Tree::from_str(std::str::from_utf8(&bytes).unwrap(), &resvg::usvg::Options::default()).expect("resvg reads the svg");
                let mut pixmap = resvg::tiny_skia::Pixmap::new(width, height).expect("pixmap");
                resvg::render(&tree, resvg::tiny_skia::Transform::identity(), &mut pixmap.as_mut());
                Some((pixmap.data().to_vec(), false))
            }
            "png" => {
                let pixmap = resvg::tiny_skia::Pixmap::decode_png(&bytes).expect("tiny-skia reads the png");
                assert_eq!((pixmap.width(), pixmap.height()), (width, height));
                Some((pixmap.data().to_vec(), false))
            }
            "dwg" => {
                assert!(bytes.starts_with(b"AC10"));
                None
            }
            "pdf" => {
                let document = hayro::Pdf::new(std::sync::Arc::new(bytes)).expect("hayro opens the pdf");
                let pixmap = hayro::render(&document.pages()[0], &hayro::InterpreterSettings::default(), &hayro::RenderSettings::default());
                assert_eq!((u32::from(pixmap.width()), u32::from(pixmap.height())), (width, height));
                Some((pixmap.data_as_u8_slice().to_vec(), true))
            }
            _ => {
                assert!(std::str::from_utf8(&bytes).unwrap().contains("EOF"));
                None
            }
        };
        let Some((pixels, on_white)) = pixmap else { continue };
        for sample in fixture["samples"].as_array().unwrap() {
            let [x, y]: [u32; 2] = serde_json::from_value(sample["at"].clone()).unwrap();
            let mut expected: [u8; 4] = serde_json::from_value(sample["rgba"].clone()).unwrap();
            if on_white && expected[3] == 0 {
                expected = [255; 4];
            }
            let start = ((y * width + x) * 4) as usize;
            close(sample, pixels[start..start + 4].try_into().unwrap(), expected, tolerance, format.id);
        }
    }
    retire(snapshot, channels);
}

#[test]
fn an_export_released_at_any_turn_holds_nothing() {
    let fixture = fixture();
    let (snapshot, channels) = graph(&fixture["wires"]);
    for format in drawing_formats() {
        let total = run(format, &snapshot, &channels, &fixture["scenes"]).turns;
        for cancelled_after in 0..total {
            let mut steps = ExportSteps::default();
            for _ in 0..cancelled_after {
                steps.turn(format, &snapshot, &channels, |handle| fixture["scenes"][handle].to_string()).expect(format.id);
            }
            steps.release();
            assert!(!steps.holds_output(), "{} {cancelled_after}", format.id);
            assert_eq!(steps.held_bytes(), 0, "{} {cancelled_after}", format.id);
        }
    }
    retire(snapshot, channels);
}

#[test]
fn refusals_are_worded_in_english_and_german() {
    let fixture = fixture();
    let worded = |key: &str| format!("{} / {}", fixture["refusals"][key]["en"].as_str().unwrap(), fixture["refusals"][key]["de"].as_str().unwrap());
    assert_eq!(EVALUATION_FAILED, worded("evaluationFailed"));
    assert_eq!(NO_DRAWING, worded("noDrawing"));
    let (snapshot, channels) = graph(&serde_json::json!([]));
    for format in drawing_formats() {
        let refused = ExportSteps::default().turn(format, &snapshot, &channels, |_| String::new()).err();
        assert_eq!(refused, Some(worded("noDrawing")), "{}", format.id);
    }
    retire(snapshot, channels);
    let deep = (0..40).fold(serde_json::json!({"$schema": "draw.drawing", "handle": "a"}), |inner, _| serde_json::json!({ "nested": inner }));
    let (snapshot, channels) = graph(&serde_json::json!([{"to": "output-preview", "fromPort": "drawing", "delivers": deep}]));
    let refused = ExportSteps::default().turn(&EXPORT_FORMATS[0], &snapshot, &channels, |_| String::new()).err();
    assert_eq!(refused, Some(worded("tooDeep")));
    retire(snapshot, channels);
}
