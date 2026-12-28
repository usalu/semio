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
