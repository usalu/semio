//! 🧪️ Files far above the command wire arrive in pieces and end in one edit, a bounded step at a time; the `png` crate writes the pictures.
use semio_framework::MediaError;
use semio_framework_value::DslValue;
use semio_plugin::NaturalFileStream;
use semio_s_artifact_draw_drawing_editor_io_commands::{document_stream, image_stream};
use semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot;
use semio_s_artifact_draw_drawing_model::DrawingLayerNode;
use semio_s_artifact_draw_drawing_mutations::DrawingMutation;

struct Imported {
    mutations: Vec<DrawingMutation>,
    notice: Option<String>,
    steps: usize,
}

/// 📥️ Pushes one file in pieces and takes steps until the edit is there.
fn run_on(snapshot: &DrawingSnapshot, action: &str, name: &str, file: &[u8]) -> Result<Imported, MediaError> {
    let args = DslValue::object([("fileName".to_string(), DslValue::String(name.into()))]);
    let mut stream: Box<dyn NaturalFileStream<Vec<DrawingMutation>>> = if action == "importImage" { image_stream::stream(Some(&args), snapshot)? } else { document_stream::stream(Some(&args), snapshot)? };
    for chunk in file.chunks(65_536) {
        stream.push(chunk)?;
    }
    for steps in 1..1_000_000 {
        if let Some(mutations) = stream.finish()? {
            return Ok(Imported { mutations, notice: stream.take_notice().map(|notice| notice.code), steps });
        }
    }
    panic!("the import did not finish")
}

fn run(action: &str, name: &str, file: &[u8]) -> Result<Imported, MediaError> {
    run_on(&DrawingSnapshot::default(), action, name, file)
}

fn applied(mutations: &[DrawingMutation]) -> DrawingSnapshot {
    let mut snapshot = DrawingSnapshot::default();
    for mutation in mutations {
        semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut snapshot, mutation).expect("an imported operation applies");
    }
    snapshot
}

/// 🧷️ Law: a drawing exported as JSON arrives whole at 100, 110, 129, 500 and 1 000 layers, below and far above the command wire, as one
/// edit whose layers are the exported ones.
#[test]
fn an_exported_drawing_of_many_layers_is_imported_whole() {
    for count in [100_usize, 110, 129, 500, 1_000] {
        let rectangles: String = (0..count - 1).map(|at| format!("<rect x=\"{}\" y=\"{}\" width=\"5\" height=\"5\"/>", at % 40 * 6, at / 40 * 6)).collect();
        let svg = format!("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 240 200\"><g>{rectangles}</g></svg>");
        let drawn = applied(&run("importDocument", "many.svg", svg.as_bytes()).expect("svg").mutations);
        let json = semio_framework_pack_json::to_json_string(&drawn);
        let imported = run("importDocument", "many.json", json.as_bytes()).unwrap_or_else(|error| panic!("{count} layers, {} bytes: {error:?}", json.len()));
        eprintln!("[TRACE] {count} layers: {} bytes, {} operations, {} steps", json.len(), imported.mutations.len(), imported.steps);
        assert_eq!(applied(&imported.mutations).layers, drawn.layers, "{count} layers, {} bytes", json.len());
    }
}

fn noise_png(width: u32, height: u32) -> Vec<u8> {
    let pixels: Vec<u8> = (0..width * height * 4).map(|at| (at.wrapping_add(1).wrapping_mul(2_654_435_761) >> 13) as u8).collect();
    let mut file = Vec::new();
    let mut encoder = png::Encoder::new(&mut file, width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.set_compression(png::Compression::Fast);
    encoder.write_header().unwrap().write_image_data(&pixels).unwrap();
    file
}

/// 📷️ The progressive fixture photograph with comment segments until it has at least `bytes`.
fn padded_jpeg(bytes: usize) -> Vec<u8> {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🧬️schema/🖼️picture-pixels/🧫️fixtures/🔣️.json")).unwrap();
    let row = fixture["pictures"].as_array().unwrap().iter().find(|row| row["name"] == "jpeg-progressive").unwrap();
    let file = base64_codec::base64_standard_decode(row["data"].as_str().unwrap().as_bytes()).unwrap();
    let mut padded = file[..2].to_vec();
    while padded.len() < bytes {
        padded.extend_from_slice(&[0xff, 0xfe, 0xff, 0xff]);
        padded.resize(padded.len() + 65_533, b'x');
    }
    padded.extend_from_slice(&file[2..]);
    padded
}

fn svg(body: &str, padding: usize) -> String {
    format!("<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"100\" height=\"100\">{body}<!--{}--></svg>", " ".repeat(padding))
}

fn rectangles(count: usize) -> String {
    (0..count).map(|at| format!("<rect x=\"{}\" y=\"{}\" width=\"4\" height=\"4\"/>", at % 100, at / 100)).collect()
}

fn layers(mutations: &[DrawingMutation]) -> Vec<&DrawingLayerNode> {
    mutations.iter().filter_map(|mutation| match mutation { DrawingMutation::CreateLayer(create) => Some(create.layer.as_ref()), _ => None }).collect()
}

fn names(mutations: &[DrawingMutation]) -> Vec<String> {
    layers(mutations).into_iter().map(|layer| semio_s_artifact_draw_drawing_model::layer_base(layer).name.to_string_owner()).collect()
}

#[test]
fn a_layer_is_named_after_its_file_and_the_next_one_cascades() {
    let file = noise_png(8, 8);
    let mut snapshot = DrawingSnapshot::default();
    let mut places = Vec::new();
    for _ in 0..3 {
        let done = run_on(&snapshot, "importImage", "beach.final.jpg", &file).unwrap();
        assert_eq!(names(&done.mutations), ["beach.final"]);
        places.extend(layers(&done.mutations).into_iter().map(|layer| semio_s_artifact_draw_drawing_model::layer_base(layer).transform.x));
        for mutation in done.mutations {
            semio_s_artifact_draw_drawing_mutations::text::apply_drawing_mutation(&mut snapshot, &mutation).unwrap();
        }
    }
    assert_eq!(places, [0.0, 16.0, 32.0]);
}

#[test]
fn photographs_of_five_and_twenty_five_megabytes_become_one_asset_and_one_layer() {
    for (file, least) in [(padded_jpeg(5_000_000), 5_000_000), (noise_png(2_560, 2_440), 24_000_000)] {
        assert!(file.len() >= least, "{}", file.len());
        let done = run("importImage", "photo", &file).unwrap();
        assert!(matches!(done.mutations.as_slice(), [DrawingMutation::ImportImageAsset(_), DrawingMutation::CreateLayer(_)]));
        assert!(done.steps > 2, "the file is admitted in steps: {}", done.steps);
    }
}

#[test]
fn drawings_of_140_kilobytes_and_10_megabytes_come_in_on_both_actions() {
    for file in [svg(&rectangles(2_500), 0), svg(&rectangles(2_000), 10_000_000)] {
        assert!(file.len() >= 130_000);
        let added = run("importImage", "plan.svg", file.as_bytes()).unwrap();
        assert_eq!(names(&added.mutations), ["plan"]);
        assert!(added.steps > 8, "elements are read in steps: {}", added.steps);
        let replaced = run("importDocument", "plan.svg", file.as_bytes()).unwrap();
        assert!(matches!(replaced.mutations.last(), Some(DrawingMutation::SetArtboard(_))) && replaced.mutations.len() >= 2);
    }
}

#[test]
fn what_is_left_out_is_said_and_embedded_pictures_keep_their_asset() {
    let picture = format!("data:image/png;base64,{}", base64_codec::base64_standard_encode(&noise_png(2, 2)));
    let file = svg(&format!("<image width=\"2\" height=\"2\" href=\"{picture}\"/><foreignObject/>"), 0);
    for action in ["importImage", "importDocument"] {
        let done = run(action, "page.svg", file.as_bytes()).unwrap();
        assert!(done.mutations.iter().any(|mutation| matches!(mutation, DrawingMutation::ImportImageAsset(_))));
        assert_eq!(done.notice.as_deref(), Some("drawing.import.left-out"), "{action}");
    }
}

/// 📂️ Every kind the picker offers is taken by the route picker and drop use, and the name's ending says what a text is.
#[test]
fn every_offered_kind_is_taken_and_the_name_decides_first() {
    let mut taken: Vec<&str> = document_stream::ACCEPT.split(',').collect();
    taken.sort_unstable();
    assert_eq!(taken, [".dwg", ".dxf", ".json", ".pdf", ".svg", ".txt"]);
    for text in ["<b> is not markup here", "{ not json", "0\nnot a drawing exchange file"] {
        let imported = run("importDocument", "notes.txt", text.as_bytes()).unwrap_or_else(|error| panic!("{text:?}: {error:?}"));
        assert!(imported.mutations.iter().any(|mutation| matches!(mutation, DrawingMutation::CreateLayer(_))), "{text:?} comes in as text");
    }
}

#[test]
fn a_file_that_is_no_picture_is_refused_with_its_code() {
    for file in [&b"GIF89a not a picture"[..], b"plain words"] {
        assert!(format!("{:?}", run("importImage", "notes.png", file).err().unwrap()).contains("drawing.import.image-type"));
    }
}

#[test]
fn streamed_svg_resolves_shared_element_namespaces() {
    fn count(node: &DrawingLayerNode) -> usize { match node { DrawingLayerNode::Path(_) => 1, DrawingLayerNode::Group(group) => group.children.iter().map(count).sum(), _ => 0 } }
    fn images(node: &DrawingLayerNode) -> usize { match node { DrawingLayerNode::Image(_) => 1, DrawingLayerNode::Group(group) => group.children.iter().map(images).sum(), _ => 0 } }
    fn gradients(node: &DrawingLayerNode) -> usize { match node { DrawingLayerNode::Path(path) => usize::from(matches!(&path.base.attributes.fill, Some(semio_s_artifact_draw_drawing_model::FillStyle::LinearGradient { .. }))), DrawingLayerNode::Group(group) => group.children.iter().map(gradients).sum(), _ => 0 } }
    fn red(node: &DrawingLayerNode) -> usize { match node { DrawingLayerNode::Path(path) => usize::from(matches!(&path.base.attributes.fill, Some(semio_s_artifact_draw_drawing_model::FillStyle::Solid { color }) if *color == [1.0,0.0,0.0,1.0])), DrawingLayerNode::Group(group) => group.children.iter().map(red).sum(), _ => 0 } }
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/🪪️namespace.json")).unwrap();
    for row in rows.as_array().unwrap() {
        let source = row["source"].as_str().unwrap();
        for action in ["importDocument", "importImage"] {
            let snapshot = applied(&run(action, "namespaced.svg", source.as_bytes()).expect("SVG stream").mutations);
            assert_eq!(snapshot.layers.iter().map(count).sum::<usize>(), row["paths"].as_u64().unwrap() as usize, "{action}: {}", row["name"]);
            if let Some(expected) = row["images"].as_u64() { assert_eq!(snapshot.layers.iter().map(images).sum::<usize>(), expected as usize, "{action}: {}", row["name"]); }
            if let Some(expected) = row["gradients"].as_u64() { assert_eq!(snapshot.layers.iter().map(gradients).sum::<usize>(), expected as usize, "{action}: {}", row["name"]); }
            if let Some(expected) = row["solidRed"].as_u64() { assert_eq!(snapshot.layers.iter().map(red).sum::<usize>(), expected as usize, "{action}: {}", row["name"]); }
        }
    }
}

#[test]
fn streamed_svg_text_run_visibility_matches_shared_fixture() {
    fn collect(node: &DrawingLayerNode, parent: bool, visible: &mut Vec<bool>) {
        match node {
            DrawingLayerNode::Text(text) => visible.push(parent && text.base.visible),
            DrawingLayerNode::Group(group) => for child in group.children.iter() { collect(child, parent && group.base.visible, visible); },
            _ => {}
        }
    }
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../../../../../🚪️io/📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/📄️document/🧪️tests/🧫️fixtures/📝️text-visibility.json")).unwrap();
    for row in rows.as_array().unwrap() {
        for action in ["importDocument", "importImage"] {
            let snapshot = applied(&run(action, "text.svg", row["source"].as_str().unwrap().as_bytes()).expect("SVG stream").mutations);
            let mut visible = Vec::new();
            for node in snapshot.layers.iter() { collect(node, true, &mut visible); }
            assert_eq!(visible, serde_json::from_value::<Vec<bool>>(row["visible"].clone()).unwrap(), "{action}: {}", row["name"]);
        }
    }
}

#[test]
fn streamed_svg_depth_authority_matches_shared_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../../../../../../../../../../../../../🗄️stdio/🗿️artifacts/📰️xml/🏅️standards/🔖️1.0/🪆️subsets/🧱️base/🧪️tests/🧫️fixtures/📏️depth.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let depth = case["depth"].as_u64().unwrap() as usize;
        let source = format!("<svg>{}{}{}</svg>", fixture["open"].as_str().unwrap().repeat(depth - 1), fixture["content"].as_str().unwrap(), fixture["close"].as_str().unwrap().repeat(depth - 1));
        for action in ["importDocument", "importImage"] {
            assert_eq!(run(action, "depth.svg", source.as_bytes()).is_ok(), case["admitted"].as_bool().unwrap(), "{action}: {}", case["name"]);
        }
    }
}

#[test]
fn streamed_svg_identity_matches_shared_chunk_fixture() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🔏️svg-digest.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source = case["source"].as_str().unwrap().as_bytes();
        for chunk in fixture["chunks"].as_array().unwrap() {
            let args = DslValue::object([("fileName".to_string(), DslValue::String("identity.svg".into()))]);
            let mut stream = image_stream::stream(Some(&args), &DrawingSnapshot::default()).unwrap();
            for part in source.chunks(chunk.as_u64().unwrap() as usize) { stream.push(part).unwrap(); }
            let mutations = loop { if let Some(result) = stream.finish().unwrap() { break result; } };
            let snapshot = applied(&mutations);
            let root = snapshot.layers.get(0).expect("imported root");
            assert_eq!(semio_s_artifact_draw_drawing_model::layer_id(root).to_string_owner(), case["rootId"].as_str().unwrap());
            let mut hash = semio_s_artifact_draw_drawing_editor_commands::import_image::place::ContentHasher::default();
            for part in source.chunks(chunk.as_u64().unwrap() as usize) { hash.update(part); }
            assert_eq!(hash.finish(), case["sha256"].as_str().unwrap());
        }
    }
}

#[test]
fn streamed_binary_image_identity_survives_split_signature() {
    for (name, source) in [("image.png", noise_png(2, 2)), ("image.jpg", padded_jpeg(0))] {
        let mut baseline = None;
        for chunk in [1, 2, 65_536] {
            let args = DslValue::object([("fileName".to_string(), DslValue::String(name.into()))]);
            let mut stream = image_stream::stream(Some(&args), &DrawingSnapshot::default()).unwrap();
            for part in source.chunks(chunk) { stream.push(part).unwrap(); }
            let mutations = loop { if let Some(result) = stream.finish().unwrap() { break result; } };
            let snapshot = applied(&mutations);
            if let Some(original) = &baseline { assert_eq!(snapshot, *original, "{name} chunk {chunk}"); } else { baseline = Some(snapshot); }
        }
    }
}

#[test]
fn streamed_svg_failure_does_not_publish_success_warning() {
    let fixture: serde_json::Value = serde_json::from_str(include_str!("../🧫️fixtures/🚫️notice.json")).unwrap();
    for case in fixture["cases"].as_array().unwrap() {
        let source = format!("{}{}{}{}", fixture["prefix"].as_str().unwrap(), fixture["rectangle"].as_str().unwrap().repeat(case["rectangles"].as_u64().unwrap() as usize), fixture["unsupported"].as_str().unwrap(), fixture["suffix"].as_str().unwrap());
        for action in ["importImage", "importDocument"] {
            let args = DslValue::object([("fileName".to_string(), DslValue::String("notice.svg".into()))]);
            let mut stream = if action == "importImage" { image_stream::stream(Some(&args), &DrawingSnapshot::default()).unwrap() } else { document_stream::stream(Some(&args), &DrawingSnapshot::default()).unwrap() };
            for part in source.as_bytes().chunks(4096) { stream.push(part).unwrap(); }
            let outcome = loop { match stream.finish() { Ok(None) => {}, result => break result } };
            assert_eq!(outcome.is_ok(), case["success"].as_bool().unwrap(), "{action}: {}", case["name"]);
            if !case["success"].as_bool().unwrap() { assert!(matches!(&outcome, Err(MediaError::Payload(_, code)) if code == "drawing.import.size")); }
            let notice = stream.take_notice().map(|notice| notice.code);
            assert_eq!(notice.as_deref(), case["notice"].as_str(), "{action}: {}", case["name"]);
            assert!(stream.take_notice().is_none());
            assert!(stream.finish().is_err());
        }
    }
}
