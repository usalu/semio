#!/usr/bin/env python3
"""Ports node disable (Rust) from the live tree into release27 and import27: exact anchors, all checked before anything is written.

usage: python3 port-node-disable.py [--check]"""
import os
import sys

LIVE = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
TREES = [os.path.expanduser("~/.l/3f08/release27"), os.path.expanduser("~/.l/3f08/import27")]
OS = "🧰️framework/🛍️products/💻️os/🔨️modules/"
ENGINE = OS + "🧠️neural/⚙️engine/"
FLOW = OS + "🌊️flow/"
MODEL = FLOW + "🗿️artifacts/🌊️flow/🧱️model/"
P = "✏️s/🔌️plugins/🌀️procedural/"
ANY = "/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/"
D2 = P + "🗿️artifacts/🌀️generation2d" + ANY
D3 = P + "🗿️artifacts/🧊️generation3d" + ANY
EDIT = "🎮️commands/✏️node-graph-edit/"
WINDOW = "🎭️modes/✏️edit/🪟️windows/🕸️flow/🦀️.rs"


def live(path, start, end=None):
    text = open(os.path.join(LIVE, path), encoding="utf-8").read()
    assert text.count(start) == 1, (path, "live block", start)
    block = text[text.index(start):]
    if end is None:
        return block
    assert end in block, (path, "live block end", end)
    return block[:block.index(end)]


def before(anchor, text):
    return (anchor, text + anchor)


def after(anchor, text):
    return (anchor, anchor + text)


def swap(old, new):
    return (old, new)


FUNCTION = ENGINE + "⏱️evaluation/🧩️function/🦀️.rs"
DISPLAY = FLOW + "🖥️host/📤️publication/🖼️display/🦀️.rs"
STATUS = FLOW + "🖥️host/🚦️eval-status/🦀️.rs"
WORDS = FLOW + "🖥️host/🧯️error-words/🔣️.json"
AUTHORING = P + "🫀️foundation/🕸️graph-authoring/🦀️.rs"

MENU = live(D2 + "🕹️play-app-editor/🦀️.rs", "        let states: Vec<(&str, bool)>", "        menu.item(node_graph_delete_selection_spec(")
MARKS = live(D2 + WINDOW, "    let marks = host_snapshot\n", "    let _ = GENERATION2D_PLAY_APP_ID;\n")


def law(artifact):
    path = P + "🗿️artifacts/" + artifact + ANY + EDIT + "🧪️tests/🔬️unit/🦀️.rs"
    return live(path, "\n//#region 📴️NodeDisable\n", "//#endregion 📴️NodeDisable\n") + "//#endregion 📴️NodeDisable\n"


EDITS = {
    FUNCTION: [
        before("/// 🔖️ Every code the engine gives a failure it words itself.", live(FUNCTION, "/// 🚫️ The recorded parameter that turns a node off", "/// 🔖️ Every code the engine gives a failure it words itself.")),
        swap('pub const FAULT_CODES: [&str; 24] = ["sourceFailed",', 'pub const FAULT_CODES: [&str; 25] = ["disabled", "sourceFailed",'),
        after("pub fn caught_failure(source: &str, output: &Dictionary) -> Option<Value> {\n", "    if is_disabled_answer(output) {\n        return None;\n    }\n"),
        before("    /// 📤️ A node whose answer already exists.\n", live(FUNCTION, "    /// 📴️ The answer of the disabled node `node`.\n", "    /// 📤️ A node whose answer already exists.\n")),
        swap("Err(Refused::Failed(output)) if self.mode == Mode::Once => {", "Err(Refused::Failed(output)) if self.mode == Mode::Once || is_disabled_answer(&output) => {"),
    ],
    ENGINE + "🦀️.rs": [
        swap("MAXIMUM_REPEAT_ROUNDS, Mode, FAULT_CODES,", "MAXIMUM_REPEAT_ROUNDS, Mode, DISABLED_FAULT, DISABLED_KEY, FAULT_CODES,"),
        swap("function_tree, is_function, is_metadata, mode_of};", "function_tree, disables, is_disabled_answer, is_function, is_metadata, mode_of};"),
        before("            let catches = |port: &str| accepts_errors(neuron, operator_infos, self.registry.operator_info(&neuron.kind), port);\n", live(ENGINE + "🦀️.rs", "            if disables(&neuron.params) {\n", "            let catches = |port: &str|")),
        swap("!(catches(&synapse.to_port) && failure_of(output).is_some()) && refusal(", "!(catches(&synapse.to_port) && failure_of(output).is_some() && !is_disabled_answer(output)) && refusal("),
    ],
    ENGINE + "⏱️evaluation/🦀️.rs": [
        swap("function_tree,is_function,is_metadata,mode_of,node_failure};", "function_tree,disables,is_disabled_answer,is_function,is_metadata,mode_of,node_failure};"),
        swap("if failure_of(value).is_some()&&accepts_errors(neuron,", "if failure_of(value).is_some()&&!is_disabled_answer(value)&&accepts_errors(neuron,"),
        swap("self.phase=18;}else if !body.frames.is_empty()&&neuron.kind==INPUT_KIND{", "self.phase=18;}else if disables(&neuron.params){body.invocation=Some(Invocation::disabled(&neuron.id));body.displaced=displace(EvalDisplaced::Seeded(body.input.take().unwrap(),body.refused.take()));self.phase=60;}else if !body.frames.is_empty()&&neuron.kind==INPUT_KIND{"),
    ],
    FLOW + "🖥️host/🧾️eval-session-state/🦀️.rs": [
        after("    Blocked { ports: Vec<String> },\n", "    Disabled,\n"),
    ],
    STATUS: [
        swap('    if entry.get("error").is_some() {\n        return false;', '    if entry.get("error").is_some() || entry.get("disabled").is_some() {\n        return false;'),
        before("        if matches!(widget, Widget::InputSlider { .. } | Widget::InputNote { .. }", live(STATUS, "        let off = matches!(widget, Widget::Neuron", "        if matches!(widget, Widget::InputSlider")),
    ],
    FLOW + "🌉️bridge/🦀️.rs": [
        swap("        let output_dict = channels.outputs.get(id);\n", "        let answer = channels.outputs.get(id);\n        let disabled = answer.is_some_and(neural::is_disabled_answer);\n        let output_dict = answer.filter(|_| !disabled);\n"),
        before("        widgets.insert(id.to_string(), semio_framework_pack_json::Value::Object(entry));\n        neural::ColdRetire::retire_cold(input_dict);\n", '        if disabled {\n            entry.insert("disabled".to_string(), semio_framework_pack_json::Value::Bool(true));\n        }\n'),
    ],
    FLOW + "🖥️host/🧾️node-facts/🦀️.rs": [
        swap("    write(&mut facts.inputs, node.inputs(), outcome.inputs, outcome.params);\n    write(&mut facts.outputs, node.outputs(), outcome.outputs, None);\n", "    let disabled = outcome.outputs.is_some_and(neural_engine::is_disabled_answer);\n    write(&mut facts.inputs, node.inputs(), outcome.inputs, outcome.params);\n    write(&mut facts.outputs, node.outputs(), outcome.outputs.filter(|_| !disabled), None);\n"),
        swap("        facts.error = reported.map(flow_evaluation_error);\n", "        facts.error = reported.filter(|_| !disabled).map(flow_evaluation_error);\n"),
    ],
    DISPLAY: [
        swap('key=="error"||(key=="out"', 'key=="error"||key=="disabled"||(key=="out"'),
        swap(" pub fn error(&self,row:&Row)->Option<&'a str>{self.output(row)?.get(\"error\")", live(DISPLAY, " fn disabled(&self,row:&Row)->bool{", " pub fn error(&self,row:&Row)") + " pub fn error(&self,row:&Row)->Option<&'a str>{self.answer(row)?.get(\"error\")"),
        swap("2+usize::from(self.error(row).is_some())", "2+usize::from(self.disabled(row)||self.error(row).is_some())"),
        swap("1=>{match self.output(row){Some(dict)=>dict.node_at_path", "1=>{match self.answer(row){Some(dict)=>dict.node_at_path"),
        swap("2 if path.len()==2=>self.error(row)", "2 if path.len()==2&&self.disabled(row)=>Ok(JsonWriteNode::Bool(true)),2 if path.len()==2=>self.error(row)"),
        swap('return ["in","out","error"].get(index)', 'return ["in","out",if self.disabled(row){"disabled"}else{"error"}].get(index)'),
        swap("1=>self.output(row).ok_or_else(absent)?.object_key_at_path", "1=>self.answer(row).ok_or_else(absent)?.object_key_at_path"),
    ],
    FLOW + "🖥️host/⏱️eval-session/🪆️cluster-levels/🦀️.rs": [
        swap("let fault = channels.outputs.get(id).and_then(", "let fault = channels.outputs.get(id).filter(|output| !neural_engine::is_disabled_answer(output)).and_then("),
    ],
    WORDS: [
        before('    "sourceFailed": {\n', live(WORDS, '    "disabled": {\n', '    "sourceFailed": {\n')),
    ],
    AUTHORING: [
        swap("Synapse, Tree, Value, INPUT_KIND, OUTPUT_KIND};", "Synapse, Tree, Value, DISABLED_KEY, INPUT_KIND, OUTPUT_KIND};"),
        swap("            Widget::Cluster { id: neuron.id.clone(), name, tree: tree.clone(), flow: nested_places(places, &neuron.id), params: Dictionary::new() }\n", live(D2 + EDIT + "🧩️authoring/🦀️.rs", "            let widget = Widget::Cluster {", "        }\n        None => neuron_to_exploded_widget")),
        swap("            let params = original.map_or_else(Dictionary::new, |neuron| neuron.params.clone());\n            let params = params.insert(\"name\"", live(D2 + EDIT + "🧩️authoring/🦀️.rs", "            let held = original.map_or_else", "            let params = params.insert(\"name\"") + "            let params = params.insert(\"name\""),
        swap("        let mut operator = false;\n", live(D2 + EDIT + "🧩️authoring/🦀️.rs", '        if key == "disabled" {\n', "        let mut operator = false;\n") + "        let mut operator = false;\n"),
    ],
    D2 + EDIT + "🦀️.rs": [
        before("    let patch = param_patch(key, value)?;\n    host.set_neuron_params", live(D2 + EDIT + "🦀️.rs", '    if key == "disabled" {\n', "    let patch = param_patch")),
    ],
    D3 + EDIT + "🦀️.rs": [
        swap("NodeGraphAuthoringRow::SetNodeParam { node_id, key, value }) => param_input(value).map(|input| change_widget_input(node_id, key, input)),\n        _ => None,\n    }));\n", 'NodeGraphAuthoringRow::SetNodeParam { node_id, key, value }) if key != "disabled" => param_input(value).map(|input| change_widget_input(node_id, key, input)),\n        _ => None,\n    }));\n' + live(D3 + EDIT + "🦀️.rs", '    leaves.extend(rows.iter().filter_map(|row| match row {\n        NodeGraphEditRow::Author(NodeGraphAuthoringRow::SetNodeParam { node_id, key, value }) if key == "disabled" => {', "    let records: Vec<NodeDragRecord>")),
    ],
    D2 + "🕹️play-app-editor/🦀️.rs": [
        after('        menu = menu.group("methods", |m| m.action("selectGeneration"));\n', MENU),
    ],
    D3 + "🦀️.rs": [
        swap("        request: &semio_plugin::ContextMenuRequest,\n        _doc: &ArtifactView<'_, Generation3dSnapshot>,\n        cfg:", "        request: &semio_plugin::ContextMenuRequest,\n        doc: &ArtifactView<'_, Generation3dSnapshot>,\n        cfg:"),
        before("        if !nodes.is_empty() {\n            let all_off = nodes.iter().all(|id| cfg.snapshot.preview_off", MENU.replace("procedural_2d_model", "procedural_3d_model")),
    ],
}

PREVIEW_STATUS_2D = "            status_json: semio_s_artifact_procedural_2d_preview_eval::content_status_json(flow_extras.status_json, host_snapshot, session, language),\n"
WINDOWS = {
    "release27": {
        D2 + WINDOW: [before("    let _ = GENERATION2D_PLAY_APP_ID;\n", MARKS), after("            status_json: flow_extras.status_json,\n", "            marks,\n")],
        D3 + WINDOW: [before("    let surface = semio_s_procedural_core_semantic_ui::accessible_scene_surface(\n        GENERATION_3D_PLAY_SURFACE_MAIN,", MARKS), after("            status_json: flow_extras.status_json,\n", "            marks,\n")],
    },
    "import27": {
        D2 + WINDOW: [before("    let _ = GENERATION2D_PLAY_APP_ID;\n", MARKS), after(PREVIEW_STATUS_2D, "            marks,\n")],
        D3 + WINDOW: [before("    let status_json = semio_s_artifact_procedural_3d_preview_eval::content_status_json(flow_extras.status_json,", MARKS), after("            status_json,\n", "            marks,\n")],
    },
}

MODEL_BLOCK = "\n" + live(MODEL + "🦀️.rs", "/// 📴️ Turning a node off through")
APPENDS = {
    MODEL + "🦀️.rs": ("impl Widget {\n    /// 📴️", MODEL_BLOCK),
    D2 + EDIT + "🧪️tests/🔬️unit/🦀️.rs": ("a_node_is_turned_off_and_on_again", law("🌀️generation2d")),
    D3 + EDIT + "🧪️tests/🔬️unit/🦀️.rs": ("a_node_is_turned_off_and_on_again", law("🧊️generation3d")),
}
NEW = [MODEL + "🧪️tests/🔬️node-disable/🦀️.rs", FLOW + "🗿️artifacts/🌊️flow/🧫️fixtures/📴️node-disable/🔣️.json"]


def plan(tree):
    writes, failures = {}, []
    for path, edits in {**EDITS, **WINDOWS[os.path.basename(tree)]}.items():
        text = open(os.path.join(tree, path), encoding="utf-8").read()
        for old, new in edits:
            count = text.count(old)
            if count != 1:
                failures.append(f"{os.path.basename(tree)}: {path}: anchor found {count} times: {old[:90]!r}")
            else:
                text = text.replace(old, new)
        writes[path] = text
    for path, (marker, block) in APPENDS.items():
        text = writes.get(path) or open(os.path.join(tree, path), encoding="utf-8").read()
        if marker in text:
            failures.append(f"{os.path.basename(tree)}: {path}: already holds {marker!r}")
        writes[path] = text.rstrip("\n") + "\n" + block
    for path in NEW:
        if os.path.exists(os.path.join(tree, path)):
            failures.append(f"{os.path.basename(tree)}: {path}: exists already")
        writes[path] = open(os.path.join(LIVE, path), encoding="utf-8").read()
    return writes, failures


plans = [(tree, *plan(tree)) for tree in TREES]
failures = [failure for _, _, found in plans for failure in found]
if failures:
    sys.exit("nothing written\n" + "\n".join(failures))
for tree, writes, _ in plans:
    if "--check" not in sys.argv:
        writes = plan(tree)[0]
        for path, text in writes.items():
            target = os.path.join(tree, path)
            os.makedirs(os.path.dirname(target), exist_ok=True)
            with open(target, "w", encoding="utf-8") as file:
                file.write(text)
    print(f"{os.path.basename(tree)}: {len(writes)} files {'checked' if '--check' in sys.argv else 'written'}")
