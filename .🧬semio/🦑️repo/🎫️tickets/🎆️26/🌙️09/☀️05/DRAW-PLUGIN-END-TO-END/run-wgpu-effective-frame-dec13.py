"""🧪 Exercise immediate Canvas utility and frame fallback in the reconciled candidate."""
from pathlib import Path
from zipfile import ZipFile

ticket = Path(__file__).parent
generated = ticket / "🗑️generated"
name = "wgpu-mounted-canvas-effective-frame-candidate-dec13.zip"
with ZipFile(generated / name) as archive:
    candidate = {entry: archive.read(entry).decode() for entry in archive.namelist() if entry.endswith(".rs")}
    canvas = next(text for entry, text in candidate.items() if entry.endswith("canvas2d-scene/🦀️.rs"))
    painter = next(text for entry, text in candidate.items() if entry.endswith("shape-fills-and-render/🦀️.rs"))
    host = next(text for entry, text in candidate.items() if entry.endswith("📐️Canvas2dHost/🎯️targets/🧊️wgpu/🦀️.rs"))
    assert painter.count("paint_layers(scene, &layers, inner,") == 1
    assert "let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);" in painter
    assert "let layers = semio_renderer_wgpu_scene_state::canvas_scene_layers(scene);" in host
    fold = canvas[canvas.index("fn fold_layers_json"):canvas.index("//#endregion 🔖️Canvas2dScene")]

harness = (ticket / "run-wgpu-shared-utility-native-dec13.py").read_text()
harness = harness.replace("wgpu-shared-frame-dec13.zip", name).replace('generated / "sfu"', 'generated / "efu"')
start = harness.index("impl Canvas {")
stop = harness.index("\nACTUAL", start)
harness = harness[:start] + fold + """impl Canvas {
    fn folded_layers_json(&self) -> std::borrow::Cow<'_, str> {
        fold_layers_json(&self.layers_json, self.overlay_layers_json.as_deref())
    }
}
""" + harness[stop:]
start = '    println!("{} shared utility cases passed",data["cases"].as_array().unwrap().len());'
new = r'''    let base = r#"[{"id":"base","role":"meta","utility":"select"}]"#;
    let overlay_utility = r#"{"id":"preview","role":"meta","utility":"transformMove"}"#;
    let frame = |hash: &str| format!(r#"{{"kind":"canvas-frame-v1","baseHash":"{hash}","leading":[{overlay_utility}],"patches":[],"trailing":[]}}"#);
    for (base, snapshot, byte_adjustment, hash_correct, array, expected) in [
        (base, false, 0, true, false, Some("transformMove")),
        (base, false, 1, true, false, Some("select")),
        (base, false, 0, false, false, Some("select")),
        (base, true, 0, true, false, Some("select")),
        ("[]", true, 0, true, true, Some("transformMove")),
        ("{", false, 0, true, false, None),
    ] {
        let hash = ui_scene::scene_lane_hash(base);
        let overlay = if array { format!("[{overlay_utility}]") } else { frame(&hash) };
        let canvas = Canvas {
            layers_json: base.to_owned(), overlay_layers_json: Some(overlay),
            lanes: vec![Lane { lane: "layers".into(), bytes: base.len() as u64 + byte_adjustment,
                              hash: if hash_correct { hash } else { "bad".into() } }],
            snapshot: snapshot.then_some(()),
        };
        let scene = UiComponentSceneNode { canvas_2d: Some(canvas) };
        assert_eq!(canvas_active_utility(&scene).as_deref(), expected);
        assert_eq!(canvas_layers_utility(&canvas_scene_layers(&scene)), expected);
    }
    println!("{} shared utility cases plus six presentation-lane and snapshot cases passed", data["cases"].as_array().unwrap().len());
'''
assert harness.count(start) == 1
harness = harness.replace(start, new)
exec(compile(harness, "run-wgpu-effective-frame-dec13.py", "exec"), {"__file__": __file__})

frame = (ticket / "run-wgpu-shared-frame-native-dec13.py").read_text()
line = 'exec(compile(body,'
offset = frame.index(line)
frame = frame[:offset] + f'body=body.replace("wgpu-shared-frame-dec13.zip", {name!r}).replace(\'generated/"sfp"\', \'generated/"efp"\')\n' + frame[offset:]
marker = "exec(compile(body,"
at = frame.index(marker)
frame = frame[:at] + 'body=body.replace("8386b8c73aa9997fffd3b2a4a92d5ca07ac601f894743eeb81b3b9d72131d4f1", "047ee87d2efc928b21cd9a9d015bee1affebb22f047d79d2307aa4eaa264e6e2")\n' + frame[at:]
exec(compile(frame, "run-wgpu-effective-frame-composition-dec13.py", "exec"))
