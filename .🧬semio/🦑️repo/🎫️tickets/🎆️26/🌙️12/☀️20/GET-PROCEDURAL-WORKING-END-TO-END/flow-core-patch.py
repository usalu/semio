"""🩹️ Writes flow-core-change.patch: the changes flow-core keeps on top of g1-m22's files, found by taking them back out of the current sources.

Usage: python3 flow-core-patch.py
"""
import difflib, pathlib

ticket = pathlib.Path(__file__).resolve().parent
root = ticket.parents[6]
M = "🧰️framework/🛍️products/💻️os/🔨️modules/"
F = M + "🌊️flow/"
N = M + "🧠️neural/⚙️engine/🧪️tests/"
read = lambda path: (root / path).read_text(encoding="utf-8")


def swap(text, new, old):
    assert text.count(new) == 1, new[:80]
    return text.replace(new, old)


def cut(text, start, end):
    first = text.index(start)
    return text[:first] + text[text.index(end, first):]


base = {}
path = F + "🌉️bridge/🦀️.rs"
base[path] = swap(read(path), '    if src.get("error").and_then(|value| value.as_atom()).is_some() {\n        return src.clone();\n    }\n', "")
path = F + "🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🗺️dag-node-conversion/🦀️.rs"
base[path] = swap(read(path), """            if let Some(spec) = kind_infos.get(neuron_kind).and_then(|info| info.variadic_output.as_ref()) {
                let count = if output_ports.is_empty() { spec.min } else { output_ports.len() };
                bag.insert("count".into(), PropertyValue::Number(count as f64));""", """            if !output_ports.is_empty() {
                bag.insert("count".into(), PropertyValue::Number(output_ports.len() as f64));
            } else if let Some(spec) = kind_infos.get(neuron_kind).and_then(|info| info.variadic_output.as_ref()) {
                bag.insert("count".into(), PropertyValue::Number(spec.min as f64));""")
path = F + "🗿️artifacts/🌊️flow/🧬️schema/📸️snapshot/🧾️host/🦀️.rs"
base[path] = swap(read(path), """                if let Some(spec) = kind_infos.get(neuron_kind).and_then(|info| info.variadic_output.as_ref()) {
                    let count = if output_ports.is_empty() { spec.min } else { output_ports.len() };
                    params = params.insert("count", NeuralValue::Atom(Atom::Decimal(count as f64)));""", """                if !output_ports.is_empty() {
                    params = params.insert("count", NeuralValue::Atom(Atom::Decimal(output_ports.len() as f64)));
                } else if let Some(spec) = kind_infos.get(neuron_kind).and_then(|info| info.variadic_output.as_ref()) {
                    params = params.insert("count", NeuralValue::Atom(Atom::Decimal(spec.min as f64)));""")
path = F + "🖥️host/📥️evaluation-source/🦀️.rs"
base[path] = swap(read(path), "let count=self.info(infos).and_then(|info|info.variadic_output.as_ref()).map(|spec|if output_ports.is_empty(){spec.min}else{output_ports.len()});", "let count=if !output_ports.is_empty(){Some(output_ports.len())}else{self.info(infos).and_then(|info|info.variadic_output.as_ref().map(|spec|spec.min))};")
path = F + "🖥️host/🌳️host-evaluation-history/🧮️evaluation-steps-and-tree-building/🦀️.rs"
text = swap(read(path), "            self.publish_held_baseline();\n", "")
text = cut(text, "    /// ♻️ Shows the held baseline", "    /// 🔌️ Consumes the wave")
publish = '                self.last_eval_json = semio_framework_pack_json::to_string(&semio_framework_pack_json::object([("error".to_string(), semio_framework_pack_json::Value::String(err.to_string()))]));'
base[path] = swap(text, publish, "                if self.last_eval_json.is_empty() || is_global_eval_error_json(&self.last_eval_json) {\n    " + publish + "\n                }")
path = M + "📺️renderer/🧑‍🎨engine/🧪️tests/🔎️renderer-twins/🟦️.ts"
text = swap(read(path), 'import itemPortsFixture from "../../../../🧠️neural/⚙️engine/🧪️tests/🧫️fixtures/🔌️item-ports.json";\n', "")
base[path] = cut(text, '  it("answers the item-port rows', '  it("refuses the drag the defect accepted')
path = M + "♾️infinite/🎲️board/⚙️engine/🧪️tests/🔬️engine-unit/🦀️.rs"
text = swap(read(path), "BoardEngine, ", "")
first = text.index("\n#[test]\nfn port_types_answer_the_item_port_rows")
rest = text.find("\n#[test]", first + 10)
base[path] = text[:first] + (text[rest:] if rest > 0 else "")
path = F + "🖥️host/🧪️tests/🔬️unit/🌊️evaluation-and-baseline-laws/🦀️.rs"
text = read(path)
base[path] = text[: text.index('#[test]\n#[cfg(not(target_arch = "wasm32"))]\nfn a_tick_with_nothing_changed')] + text[text.index("#[test]\nfn flow_eval_session_seeds_its_retained_neural_cache") :]
path = N + "🔬️unit/🦀️.rs"
base[path] = swap(read(path), '\n\ninclude!("🔌️item-port-laws/🦀️.rs");', "")
for path in [N + "🔬️unit/🔌️item-port-laws/🦀️.rs", N + "🧫️fixtures/🔌️item-ports.json", F + "🖥️host/🧪️tests/🔬️unit/🌊️evaluation-and-baseline-laws/🔢️port-count.json"]:
    base[path] = None

out = []
for path, old in base.items():
    lines = difflib.unified_diff([] if old is None else old.splitlines(True), read(path).splitlines(True), "/dev/null" if old is None else "a/" + path, "b/" + path)
    out.append("".join(line if line.endswith("\n") else line + "\n\\ No newline at end of file\n" for line in lines))
(ticket / "flow-core-change.patch").write_text("".join(out), encoding="utf-8")
print(len(base), "files,", sum(part.count("\n") for part in out), "patch lines")
