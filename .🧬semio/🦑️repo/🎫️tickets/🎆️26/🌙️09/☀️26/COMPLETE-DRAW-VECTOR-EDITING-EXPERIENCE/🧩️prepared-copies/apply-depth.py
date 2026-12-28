#!/usr/bin/env python3
"""One limit for nested layers: an edit never deepens a drawing past what the renderers draw. Run after `apply.py apply`, before `apply-shared.py`."""
import os, runpy, sys

HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = HERE.split("/.🧬semio/")[0]
ANY = f"{ROOT}/✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing/🏅️standards/🔖️1/🪆️subsets/✳️any"
APPLY = f"{ANY}/🧬️schema/🔺️diff/🩹️apply-delta/🦀️.rs"
MODEL = f"{ANY}/🧬️schema/🦀️.rs"
NOTICES = f"{ANY}/🧬️schema/📢️fault-notices/🦀️.rs"
ROWS = f"{ANY}/🧬️schema/🔺️diff/🧪️tests/🧫️fixtures/🛡️refusals/🔣️.json"

mode = sys.argv[1] if len(sys.argv) > 1 else "check"
files, missing = {}, []
if mode == "check":
    held = sys.argv
    sys.argv = [f"{HERE}/apply.py", "check"]
    files.update(runpy.run_path(f"{HERE}/apply.py", run_name="prepared")["files"])
    sys.argv = held

def text(path):
    if path not in files:
        files[path] = open(path, encoding="utf-8").read()
    return files[path]

def replace(path, old, new):
    source = text(path)
    if new in source:
        return
    if source.count(old) != 1:
        missing.append(f"{path}: {source.count(old)} matches of {old[:110]!r}")
        return
    files[path] = source.replace(old, new)

replace(MODEL, "pub fn drawing_fault(error: impl std::fmt::Display) -> semio_plugin::Fault {",
"""/// 🪆️ Nested layers an edit may reach, counting a root layer as one: what scene preparation, the clipboard and the writers take.
pub const MAXIMUM_LAYER_DEPTH: usize = 32;

/// 📏️ The deepest path of layers, walked on the heap so that any decoded drawing can be measured.
pub fn drawing_layer_depth<'a>(layers: impl Iterator<Item = &'a DrawingLayerNode>) -> usize {
    let mut waiting: Vec<(&DrawingLayerNode, usize)> = layers.map(|layer| (layer, 1)).collect();
    let mut deepest = 0;
    while let Some((layer, depth)) = waiting.pop() {
        deepest = deepest.max(depth);
        if let DrawingLayerNode::Group(group) = layer {
            waiting.extend(group.children.iter().map(|child| (child, depth + 1)));
        }
    }
    deepest
}

pub fn drawing_fault(error: impl std::fmt::Display) -> semio_plugin::Fault {""")

replace(APPLY, "    let mut journal = LayerJournal::default();\n    let outcome = rewrite_layers(layers, delta, &mut journal);\n",
"""    let deepens = !delta.inserted.is_empty() || !delta.moved.is_empty() || delta.modified.iter().any(|entry| entry.patch.layer.is_some());
    let allowed = if deepens { semio_s_artifact_draw_drawing_model::MAXIMUM_LAYER_DEPTH.max(semio_s_artifact_draw_drawing_model::drawing_layer_depth(layers.iter())) } else { usize::MAX };
    let mut journal = LayerJournal::default();
    let outcome = rewrite_layers(layers, delta, &mut journal).and_then(|()| {
        if allowed != usize::MAX && semio_s_artifact_draw_drawing_model::drawing_layer_depth(layers.iter()) > allowed {
            return Err(protocol::MutationApplyError::new("mutation.apply.invalid-value", "drawing.layer.too-deep").at(["depth"]));
        }
        Ok(())
    });
""")

replace(NOTICES, '            ("drawing.group.unlock", ', '            ("drawing.layer.too-deep", LocalizedLabel::native("Layers can be nested 32 deep. Ungroup first, or keep this outside the group.", "Ebenen lassen sich 32 Stufen tief verschachteln. Löse zuerst eine Gruppe auf oder lass dies außerhalb der Gruppe.")),\n            ("drawing.group.unlock", ')

import json
if '"nested-past-the-limit"' not in text(ROWS):
    fixture = json.loads(text(ROWS))
    def group(depth):
        node = json.loads(json.dumps(fixture["base"]["layers"][0]))
        node["id"] = node["name"] = f"deep{depth}"
        for level in range(depth - 1, 0, -1):
            outer = json.loads(json.dumps(fixture["base"]["layers"][1]))
            outer["id"] = outer["name"] = f"deep{level}"
            outer["children"] = [node]
            node = outer
        return node
    fixture["rows"].append({"name": "nested-past-the-limit", "diff": {"layers": {"inserted": [{"parentId": "G", "index": 0, "layer": group(32)}]}}, "code": "mutation.apply.invalid-value", "target": ["layers", "depth"]})
    files[ROWS] = json.dumps(fixture, ensure_ascii=False, indent=1)

if missing:
    print("\n".join(missing))
    sys.exit(1)
if mode == "apply":
    for path, source in files.items():
        open(path, "w", encoding="utf-8").write(source)
    print(f"apply: wrote {len(files)} files")
else:
    print(f"check: every anchor matches, {len(files)} files would change")
