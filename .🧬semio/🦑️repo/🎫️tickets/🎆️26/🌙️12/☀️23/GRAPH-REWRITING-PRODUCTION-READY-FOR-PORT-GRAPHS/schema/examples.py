"""Writes the three port-graph example rules: asset graphs, DSL documents, Rust and TypeScript example modules."""
import json, os, struct

ANY = "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/🪆️subsets/✳️any/"

def word(x):
    return {"bits": struct.pack(">d", x).hex()}

def node(name, kind, x, y, label=None):
    return {"id": {"value": name}, "kind": kind, "label": label or name, "position": {"x": word(x), "y": word(y)}, "width": word(96), "height": word(48),
            "ports": [{"name": "in", "kind": "in", "category": "Connector", "properties": []}, {"name": "out", "kind": "out", "category": "Connector", "properties": []}], "properties": []}

def wire(name, source, target):
    return {"id": {"value": name}, "source": {"value": source}, "target": {"value": target}, "sourcePort": "out", "targetPort": "in", "kind": "Connection", "label": "", "properties": []}

def q(value):
    return json.dumps(value, ensure_ascii=False)

def rule_node(var, kind, role, ports, ensure=False, group=None):
    text = f'var={q(var)} kind={q(kind)} role={role}' + (f' group={q(group)}' if group else "") + f' ensure={str(ensure).lower()}'
    return "{" + text + " ports=[" + " ".join("{" + f'id={q(i)} direction={d}' + "}" for i, d in ports) + "]}"

def rule_edge(var, role, source, target, group=None):
    end = lambda e: f'node={q(e[0])} port={q(e[1])}'
    text = f'var={q(var)} kind="Connection" role={role}' + (f' group={q(group)}' if group else "")
    return "{" + text + f' ensure=false directed=true source={end(source)} target={end(target)}' + "}"

EXAMPLES = [
    {"id": "prune-stubs", "dir": "✂️prune-stubs", "icon": "scissors", "en": "Prune stubs", "de": "Stummel entfernen", "name": "Hub with three stubs",
     "nodes": [node("hub", "Piece", 0, 0), node("stub-1", "Stub", 160, -80), node("stub-2", "Stub", 160, 0), node("stub-3", "Stub", 160, 80)],
     "edges": [wire("w1", "hub", "stub-1"), wire("w2", "hub", "stub-2"), wire("w3", "hub", "stub-3")],
     "rule": [rule_node("p", "Piece", "preserve", [("out", "out")]), rule_node("s", "Stub", "delete", [("in", "in")])],
     "wires": [rule_edge("e", "delete", ("p", "out"), ("s", "in"))],
     "layout": 'p={x=0 y=0} s={x=220 y=0}', "limits": (1000, 16384, 4096)},
    {"id": "cap-open-ports", "dir": "🧢️cap-open-ports", "icon": "shield", "en": "Cap open ports", "de": "Offene Anschlüsse verschließen", "name": "Three pieces, one already capped",
     "nodes": [node("a", "Piece", 0, 0), node("b", "Piece", 0, 120), node("c", "Piece", 0, 240), node("lid", "Cap", 160, 240)],
     "edges": [wire("w1", "c", "lid")],
     "rule": [rule_node("c", "Cap", "create", [("in", "in")]), rule_node("p", "Piece", "preserve", [("out", "out")]), rule_node("x", "Cap", "forbid", [("in", "in")], group="capped")],
     "wires": [rule_edge("e", "create", ("p", "out"), ("c", "in")), rule_edge("f", "forbid", ("p", "out"), ("x", "in"), group="capped")],
     "layout": 'c={x=220 y=-80} p={x=0 y=0} x={x=220 y=80}', "limits": (1000, 16384, 4096)},
    {"id": "grow-chain", "dir": "🌱️grow-chain", "icon": "sprout", "en": "Grow a chain", "de": "Kette wachsen lassen", "name": "One seed",
     "nodes": [node("seed", "Piece", 0, 0)], "edges": [],
     "rule": [rule_node("n", "Piece", "create", [("in", "in"), ("out", "out")]), rule_node("p", "Piece", "preserve", [("out", "out")])],
     "wires": [rule_edge("e", "create", ("p", "out"), ("n", "in"))],
     "layout": 'n={x=220 y=0} p={x=0 y=0}', "limits": (32, 256, 64)},
]

def write(path, text):
    os.makedirs(os.path.dirname(path), exist_ok=True)
    open(path, "w").write(text)

if __name__ == "__main__":
    for e in EXAMPLES:
        child = f"rewriting-{e['id']}-content"
        assets = ANY + f"🖼️assets/{e['dir']}/"
        write(assets + "🪆️working-graph/🔣️.json", json.dumps({"schema": "stdio.semio.graph", "nodes": e["nodes"], "edges": e["edges"]}, ensure_ascii=False, indent=2) + "\n")
        steps, elements, matches = e["limits"]
        write(assets + "🗣️.dsl.semio", "semio trinity.rewriting.dsl v1\n"
              f'working-graph=schema="trinity.graph" name={q(e["name"])} manifest-id="nakagin" manifest=node-kinds=[] edge-kinds=[] port-kinds=[] camera=x=0 y=0 zoom=1 content=child_id={q(child)} target=artifact-id={q(child)} artifact-kind="s.stdio.semio" standard="v1" subset="graph" query=""\n'
              f'rule=nodes=[{" ".join(e["rule"])}] edges=[{" ".join(e["wires"])}] assignments=[] parameters=[] strategy=mode=exhaustive dangling=delete injective=true limits=steps={steps} elements={elements} matches={matches}\n'
              "parameter-bindings={}\n"
              f'rule-layout={{{e["layout"]}}}\n')
        example = ANY + f"📚️examples/{e['dir']}/"
        write(example + "🦀️.rs", f'''//! 📚️ Example `{e["id"]}`.

use semio_plugin::ExampleSource;
use semio_ui_locale::LocalizedLabel;

pub const ID: &str = "{e["id"]}";
pub fn label() -> LocalizedLabel {{
    LocalizedLabel::native("{e["en"]}", "{e["de"]}")
}}
pub const ICON: &str = "{e["icon"]}";
pub const PRIMARY_TEXT: &str = include_str!("../../🖼️assets/{e["dir"]}/🗣️.dsl.semio");
pub fn source() -> ExampleSource {{
    ExampleSource::new(ID, label(), PRIMARY_TEXT, ICON)
}}
''')
        write(example + "🟦️.ts", f'''/** 📚️ Example `{e["id"]}`. */
export const id = "{e["id"]}";
export const label = {{ en: "{e["en"]}", de: "{e["de"]}" }} as const;
export const icon = "{e["icon"]}";
''')

    content = ANY + "🪆️content/🦀️.rs"
    text = open(content).read()
    start = text.index('    let dialect = &handle.target.dialect;\n    if child_id == "nakagin-jack-demo-content"')
    end = text.index("    Ok(None)\n}", start)
    rows = "".join(f'        ("rewriting-{e["id"]}-content", include_str!("../🖼️assets/{e["dir"]}/🪆️working-graph/🔣️.json")),\n' for e in EXAMPLES)
    text = text[:start] + '''    let dialect = &handle.target.dialect;
    let shipped = EXAMPLE_GRAPHS.iter().find(|(id, _)| *id == child_id);
    if let Some((_, graph)) = shipped.filter(|_| handle.target.artifact_id == child_id && dialect.artifact_kind == "s.stdio.semio" && dialect.standard == "v1" && dialect.subset == "graph") {
        let child = semio_s_artifact_stdio_semio_graph::io::text::snapshot::decode_semio_graph_snapshot_json(graph)?;
        return Ok(Some(child.encode_pack()));
    }
''' + text[end:]
    marker = "/// 🆕️ Creates a blank rule"
    text = text.replace(marker, '''/// 🖼️ The working graphs of the shipped examples, by child id.
pub const EXAMPLE_GRAPHS: &[(&str, &str)] = &[
        ("nakagin-jack-demo-content", include_str!("../🖼️assets/🎬️demo/🪆️working-graph/🔣️.json")),
''' + rows + "];\n\n" + marker)
    text = text.replace('''pub const EXAMPLE_GRAPHS: &[(&str, &str)] = &[
        (''', '''pub const EXAMPLE_GRAPHS: &[(&str, &str)] = &[
    (''').replace('''\n        ("rewriting-''', '''\n    ("rewriting-''')
    open(content, "w").write(text)

    def mounts(indent, render):
        return "".join(render(e) for e in EXAMPLES)

    layout = ANY + "🧬️schema/🌳️typed/🗂️layout/📦️packages/🦀️rust/🦀️.rs"
    text = open(layout).read()
    block = "".join(f'''    #[path = "."]
    pub mod {e["id"].replace("-", "_")} {{
        #[path = "../../../../../📚️examples/{e["dir"]}/🦀️.rs"]
        mod component;
        pub use component::*;
    }}
''' for e in EXAMPLES)
    text = text.replace('pub mod examples {\n    #[path = "."]\n    pub mod demo {', 'pub mod examples {\n' + block + '    #[path = "."]\n    pub mod demo {', 1)
    open(layout, "w").write(text)

    for path in ["✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🦀️.rs", "✏️s/🔌️plugins/🔱️trinity/🗿️artifacts/♻️rewriting/🏅️standards/🔖️1/📦️packages/🦀️rust/🪞️mirror/🦀️.rs"]:
        text = open(path).read()
        block = "".join(f'''    #[path = "."]
    pub mod {e["id"].replace("-", "_")} {{
        pub use semio_s_artifact_trinity_rewriting_layout::examples::{e["id"].replace("-", "_")}::*;
    }}
''' for e in EXAMPLES)
        text = text.replace('pub mod examples {\n    #[path = "."]\n    pub mod demo {', 'pub mod examples {\n' + block + '    #[path = "."]\n    pub mod demo {', 1)
        open(path, "w").write(text)

    subset = ANY + "🦀️.rs"
    text = open(subset).read()
    text = text.replace("vec![crate::examples::demo::source()]", "vec![crate::examples::demo::source(), " + ", ".join(f"crate::examples::{e['id'].replace('-', '_')}::source()" for e in EXAMPLES) + "]")
    open(subset, "w").write(text)
