"""🧪️ Applies the prepared draw test-target edits in one go: every match must be exact, or nothing is written. `--check` writes nothing."""
import pathlib, sys

ROOT = pathlib.Path(__file__).resolve().parents[7]
D = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/"
S = D + "✳️any/"
E = S + "✏️editor/"
texts, failures = {}, []

def read(path):
    if path not in texts:
        texts[path] = (ROOT / path).read_text(encoding="utf-8")
    return texts[path]

def replace(step, path, old, new, count=1):
    text = read(path)
    if text.count(old) != count:
        failures.append(f"{step}: {path}: expected {count} of {old[:70]!r}, found {text.count(old)}")
        return
    texts[path] = text.replace(old, new)

def cut(step, path, start, end, new="", keep_end=False):
    text = read(path)
    at = text.find(start)
    to = text.find(end, at + len(start)) if at >= 0 else -1
    if text.count(start) != 1 or to < 0:
        failures.append(f"{step}: {path}: region {start[:60]!r} not found exactly once")
        return
    texts[path] = text[:at] + new + text[to + (0 if keep_end else len(end)):]

replace("1", S + "🧬️schema/🧮️geometry/📷️raster/🧪️tests/🔬️unit/🦀️.rs", "stroke_tile:None},fill_tile:None,stroke_tile:None}", "stroke_tile:None}}")
replace("2", D + "🏷️metadata/📦️packages/🦀️rust/Cargo.toml", "semio-s-artifact-draw-drawing-mutations = { workspace = true }\n", 'semio-s-artifact-draw-drawing-mutations = { workspace = true, features = ["testkit"] }\n')
replace("3", S + "🧬️schema/🎬️scene/🛟support/📦️packages/🦀️rust/Cargo.toml", "semio-framework-trace = { workspace = true }\n", 'semio-framework-trace = { workspace = true }\nsemio-s-artifact-draw-drawing-model = { workspace = true, features = ["testkit"] }\n')
replace("4", E + "🖐️gesture-owners/🦀️.rs", "    fn carries_over(", "    pub fn carries_over(")
replace("5", E + "🧪️tests/🔬️unit/🎛️selection-laws/🦀️.rs", "canvas_window::render(Some(&plan),", "canvas_window::render::<geometry_session::LaneSegment>(Some(&plan),", 3)

unit = E + "📋️clipboard/🧪️tests/🔬️unit/🦀️.rs"
cut("6a", unit, "    let mut selections=Vec::new();\n", "assert_eq!(ids.len(),9);\n")
cut("6b", unit, "#[test]\nfn drawing_clipboard_world_placement_matches_neutral_fixtures", "#[test]\nfn drawing_clipboard_assets_and_cut_inverse_are_atomic", keep_end=True)
cut("6c", unit, "    let mut target=DrawingSnapshot{id:\"document\".into(),..Default::default()};let original=target.clone();", "\n")
cut("6d", unit, "    let mut target=semio_s_artifact_draw_drawing_model::create_drawing_group_layer(semio_s_artifact_draw_drawing_model::identity::DrawingIdentity::admit(((\"target\")).to_string().into()).expect(\"nonempty authored identity\"), \"target\");layer_base_mut(&mut target).id=\"target\".into();layer_base_mut(&mut target).transform.x=-31.0;", "\n}\n", new="}\n")
cut("6e", unit, "fn admitted_paste(", "\n")
runtime = E + "📋️clipboard/🧪️tests/🪟️runtime/🦀️.rs"
if "mod paste;" not in read(runtime):
    texts[runtime] = read(runtime).rstrip("\n") + '\n\n#[path = "../📋️paste/🦀️.rs"]\nmod paste;\n'

replace("7", E + "🎮️commands/✂️delete-selection/🧪️tests/🔬️unit/🦀️.rs", "fn paths()->DrawingSnapshot {", """fn plan(document:&DrawingSnapshot,utility:&str,ids:&[String],point_ids:&[String])->Result<Emit<DrawingMutation,NoConfigMutation>,Fault> {
    semio_s_artifact_draw_drawing_editor_commands::delete_selection::plan(document,utility,ids,point_ids,&semio_s_artifact_draw_drawing_editor_interaction::terminology::DrawingPlayLabels::NATIVE_EN)
}

fn paths()->DrawingSnapshot {""")

canvas = S + "👁️viewer/🎭️modes/👁️view/🪟️windows/🖼️canvas/"
cut("8a", canvas + "🦀️.rs", "    let requests = semio_plugin::WindowResourceRequests::scene(view, BODY_KEY)\n", "    )\n}\n", new="""    let scene = camera_scene(plan, Some(revision), document, config, Some(frame))?;
    raster_surface(scene, raster.lane, raster.digest, raster.segments, view)
}

/// 🚚️ Publishes `scene`, whose inline layers become their own lane, with one page of the borrowed raster lane.
fn raster_surface<S: semio_plugin::ScenePageSegment, P: semio_plugin::ScenePageSource + ?Sized>(scene: Canvas2dScene, lane: &P, digest: u64, segments: &[S], view: &semio_plugin::ViewModel) -> UiAssemblyResult<BuiltNode> {
    let requests = semio_plugin::WindowResourceRequests::scene(view, BODY_KEY)
        .ok_or_else(|| semio_plugin::PluginAssemblyError::new("drawing.viewer.canvas", "Raster scene page receiver required"))?;
    semio_plugin::canvas2d_surface_from_borrowed_pages(
        SURFACE_ID, scene, semio_plugin::Canvas2dSceneLane::RasterSources,
        lane, digest, segments,
        semio_plugin::surface_name(view.locale, "Drawing canvas", "Zeichenfläche"), None, &requests,
    )
}
""")

test = canvas + "🧪️tests/🔬️unit/🦀️.rs"
start = "#[test]\nfn mounted_viewer_advertises_both_borrowed_lanes() {"
body = read(test)
if body.count(start) != 1:
    failures.append(f"8b: {test}: test not found exactly once")
else:
    texts[test] = body[:body.find(start)] + """#[test]
fn mounted_viewer_advertises_both_borrowed_lanes() {
    struct Segment { length: usize, digest: u64 }
    impl semio_plugin::ScenePageSegment for Segment {
        fn start(&self) -> usize { 0 }
        fn end(&self) -> usize { self.length }
        fn digest(&self) -> u64 { self.digest }
    }
    let document = semio_s_artifact_draw_drawing_model::snapshot::DrawingSnapshot { artboard: Some(semio_s_artifact_draw_drawing_model::DrawingArtboard { width: 200.0,height: 300.0 }),..Default::default() };
    let payload = serde_json::json!([{ "assetId": "bitmap" }]).to_string();
    let digest = u64::from_str_radix(&semio_ui_scene::scene_lane_hash(&payload), 16).unwrap();
    let segment = Segment { length: payload.len(), digest: semio_ui_contract::window_resource::WindowResource::new("viewer", "fixture", &payload).unwrap().digest };
    let view = semio_framework::ViewModel {
        window_id: Some("viewer".into()),
        tree_windows: vec![semio_framework::TreeWindowRequest { body_key: BODY_KEY.into(), node_key: semio_ui_contract::window_resource::WINDOW_RESOURCE_SCENE_SUPPORT_KEY.into(), open: None, offset: 0, rows: 0 }],
        ..semio_framework::ViewModel::new(semio_ui_locale::Locale::En, semio_ui_locale::Terminology::Native)
    };
    let bounds = [-4.0, -3.0, 100.0, 200.0];
    let scene = camera_scene(Some(&DocumentScenePlan::default()), None, &document, &config::DrawingViewerCanvasWindowConfig::default(), Some(MountedFrame { dimensions: [100.0, 200.0], bounds })).unwrap();
    let inline = scene.layers_json.len();
    let tree = semio_plugin::built_to_component_tree(raster_surface(scene, &payload, digest, std::slice::from_ref(&segment), &view).unwrap());
    let scene: Canvas2dScene = match &tree.root.component { semio_plugin::Component::Surface(surface) => semio_ui_scene::decode(surface).unwrap(), _ => panic!("viewer must publish a canvas surface") };
    assert_eq!(scene.lanes.iter().map(|lane| lane.lane.as_str()).collect::<Vec<_>>(), vec!["layers", "rasterSources"]);
    assert_eq!(scene.lanes.iter().map(|lane| lane.bytes as usize).collect::<Vec<_>>(), vec![inline, payload.len()]);
    assert_eq!(scene.framing.unwrap().bounds, bounds);
    semio_plugin::artifact_app_laws::project_and_retire_fixture_tree(tree).unwrap();
}
"""

companion = S + "🧬️schema/🧪️tests/🥣️companion/"
replace("9a", companion + "🦀️.rs", "pub mod io_unit;\n", 'pub mod io_unit;\n#[path = "../../../🚪️io/🧪️tests/📼️recorded-bytes/🦀️.rs"]\npub mod recorded_bytes;\n#[path = "../../../🚪️io/🧪️tests/🧱️field-after-paint/🦀️.rs"]\npub mod field_after_paint;\n')
replace("9b", companion + "📦️packages/🦀️rust/Cargo.toml", "[dev-dependencies]\n", "[dev-dependencies]\nsemio-framework-diagnostic = { workspace = true }\nsemio-framework-dsl-record = { workspace = true }\nsemio-framework-dsl-record-derive = { workspace = true }\nsemio-framework-hash = { workspace = true }\nsemio-framework-pack-json = { workspace = true }\n")

if failures:
    sys.exit("nothing written:\n" + "\n".join(failures))
if "--check" not in sys.argv:
    for path, text in texts.items():
        (ROOT / path).write_text(text, encoding="utf-8")
print(("checked" if "--check" in sys.argv else "written"), len(texts), "files")
