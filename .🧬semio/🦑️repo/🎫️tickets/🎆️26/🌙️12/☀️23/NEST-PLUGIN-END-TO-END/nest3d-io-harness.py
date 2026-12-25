"""Compiles the nest3d io and example modules with plain rustc against the real snapshot types (derives stripped),
checks the example builders against their assets and writes the export goldens. No framework crate is built."""
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

repo = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "AGENTS.md").is_file())
subset = repo / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
fixture_path = subset / "🚪️io/📤️export/🧪️tests/🧫️fixtures/🔣️.json"
KEEP = ("Clone", "Copy", "Debug", "Default", "PartialEq", "Eq", "PartialOrd", "Ord")


def stripped_snapshot():
    source = (subset / "🧬️schema/📸️snapshot/🦀️.rs").read_text("utf-8").split("macro_rules! mesh_child_field")[0]
    out = []
    for line in source.splitlines():
        bare = line.strip()
        if bare.startswith("#[derive("):
            names = [n.strip() for n in bare[len("#[derive("):-2].split(",")]
            out.append(f"#[derive({', '.join(n for n in names if n in KEEP)})]")
        elif bare.startswith("#[") and bare != "#[default]":
            continue
        elif not bare.startswith(("use ", "//!")):
            out.append(line)
    stub = "#[derive(Clone, Debug, Default, PartialEq)]\npub struct SemioMeshSnapshot;\n#[derive(Clone, Debug, Default, PartialEq)]\npub struct ArtifactChild<T> { pub child_id: String, pub kind: std::marker::PhantomData<T> }\n"
    return stub + "\n".join(out)


def quoted(text):
    return json.dumps(text, ensure_ascii=False) + ".into()"


def option(row, key, render):
    return f"Some({render(row[key])})" if key in row else "None"


def number(value):
    return repr(float(value))


def numbers(values, render=number):
    return "vec![" + ", ".join(render(v) for v in values) + "]"


def shape(value, kind):
    if value["kind"] == "box":
        return f"{kind}::Box {{ width: {number(value['width'])}, depth: {number(value['depth'])}, height: {number(value['height'])} }}"
    if value["kind"] == "cylinder":
        return f"{kind}::Cylinder {{ radius: {number(value['radius'])}, height: {number(value['height'])} }}"
    return f"{kind}::Mesh {{ positions: {numbers(value['positions'])}, indices: {numbers(value['indices'], str)} }}"


def orientation(value):
    if isinstance(value, str):
        return f"Orientation3d::{value}"
    return "Orientation3d::List { quaternions: " + numbers(value["List"]["quaternions"], numbers) + " }"


def boolean(value):
    return "true" if value else "false"


def part(row):
    color = lambda c: f"Color {{ r: {c['r']}, g: {c['g']}, b: {c['b']}, a: {c['a']} }}"
    return (f"Part3d {{ id: {quoted(row['id'])}, label: {option(row, 'label', quoted)}, shape: {shape(row['shape'], 'Shape3d')}, quantity: {row['quantity']}, priority: {row['priority']}, "
            f"value: {number(row['value'])}, mass: {number(row['mass'])}, centre_of_mass: {option(row, 'centreOfMass', numbers)}, orientation: {orientation(row['orientation'])}, stackable: {boolean(row['stackable'])}, "
            f"max_load: {option(row, 'maxLoad', number)}, fragile: {boolean(row['fragile'])}, group: {option(row, 'group', quoted)}, unload_order: {option(row, 'unloadOrder', str)}, clearance: {option(row, 'clearance', number)}, "
            f"allowed_container_ids: {numbers(row.get('allowedContainerIds', []), quoted)}, material: {option(row, 'material', quoted)}, color: {option(row, 'color', color)} }}")


def container(row):
    return (f"Container3d {{ id: {quoted(row['id'])}, label: {option(row, 'label', quoted)}, shape: {shape(row['shape'], 'ContainerShape3d')}, obstacles: vec![], quantity: {row['quantity']}, cost: {number(row['cost'])}, "
            f"max_mass: {option(row, 'maxMass', number)}, wall_clearance: {number(row['wallClearance'])}, loading_side: LoadingSide::{row['loadingSide']}, material: {option(row, 'material', quoted)} }}")


def rules(row):
    balance = lambda b: f"Balance {{ max_offset_x: {number(b['maxOffsetX'])}, max_offset_y: {number(b['maxOffsetY'])} }}"
    return (f"Rules3d {{ clearance: {number(row['clearance'])}, objective: Objective3d::{row['objective']}, min_support_ratio: {number(row['minSupportRatio'])}, gravity: {boolean(row['gravity'])}, balance: {option(row, 'balance', balance)}, "
            f"lifo_unload: {boolean(row['lifoUnload'])}, no_interlocking: {boolean(row['noInterlocking'])}, cavity_nesting: {boolean(row['cavityNesting'])}, work_limit: {option(row, 'workLimit', str)}, seed: {row['seed']} }}")


def placement(row):
    pose = ", ".join(f"{k}: {number(row['pose'][k])}" for k in ("x", "y", "z", "qx", "qy", "qz", "qw"))
    return f"Placement3d {{ part_id: {quoted(row['partId'])}, copy: {row['copy']}, container_id: {quoted(row['containerId'])}, container_copy: {row['containerCopy']}, pose: Pose3d {{ {pose} }}, pinned: {boolean(row['pinned'])} }}"


def document(value):
    return (f"Nest3dSnapshot {{ parts: {numbers(value['parts'], part)}, containers: {numbers(value['containers'], container)}, rules: {rules(value['rules'])}, "
            f"placements: {numbers(value['placements'], placement)} }}")


def parse(text):
    records = [line.split(" ", 1) for line in text.splitlines()[1:]]
    of = lambda keyword: [json.loads(body) for word, body in records if word == keyword]
    return {"rules": of("rules")[0], "parts": of("part"), "containers": of("container"), "placements": of("placement")}


EXAMPLES = [("mixed_carton_pallet", "📦️mixed-carton-pallet"), ("loaded_container", "🚛️loaded-container"), ("additive_build_volume", "🖨️additive-build-volume")]

MAIN = r'''
use io::export::{self, ExportError};
use io::import::{self, ImportOptions};
use io::mesh_formats::{CodecError, Locale};
use schema::snapshot::*;

fn main() {
    let out = std::path::PathBuf::from(std::env::args().nth(1).unwrap());
    __EXAMPLES__
    let document = __FIXTURE__;
    document.validate().expect("the fixture is well formed");
    let write = |name: &str, bytes: &[u8]| std::fs::write(out.join(name), bytes).unwrap();
    write("obj", export::obj::serialize(&document).unwrap().as_bytes());
    write("stl", export::stl::serialize_ascii(&document).unwrap().as_bytes());
    write("stl.bin", &export::stl::serialize(&document).unwrap());
    write("3mf", &export::threemf::serialize(&document).unwrap());
    write("csvEn", export::csv::serialize(&document, Locale::En).unwrap().as_bytes());
    write("csvDe", export::csv::serialize(&document, Locale::De).unwrap().as_bytes());
    write("json", export::json::serialize(&document).unwrap().as_bytes());
    write("textEn", export::txt::serialize(&document, Locale::En).unwrap().as_bytes());
    write("textDe", export::txt::serialize(&document, Locale::De).unwrap().as_bytes());

    let options = ImportOptions { id: "scene".into(), quantity: 2, ..Default::default() };
    for part in [
        import::stl::deserialize(&export::stl::serialize(&document).unwrap(), &options).unwrap(),
        import::stl::deserialize(export::stl::serialize_ascii(&document).unwrap().as_bytes(), &options).unwrap(),
        import::obj::deserialize(export::obj::serialize(&document).unwrap().as_bytes(), &options).unwrap(),
    ] {
        let Shape3d::Mesh { positions, indices } = &part.shape else { panic!("inline mesh expected") };
        assert_eq!((part.id.as_str(), part.quantity, indices.len() / 3), ("scene", 2, 40));
        assert!(export::bounds(positions).0.iter().all(|v| v.abs() < 1e-5), "{:?}", export::bounds(positions).0);
    }
    let scaled = import::obj::deserialize(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", &ImportOptions { scale: 25.4, ..Default::default() }).unwrap();
    assert_eq!(scaled.shape, Shape3d::Mesh { positions: vec![0.0, 0.0, 0.0, 25.4, 0.0, 0.0, 0.0, 25.4, 0.0], indices: vec![0, 1, 2] });
    assert_eq!(import::stl::deserialize(b"nonsense", &options).map(|_| ()).is_err(), true);
    assert_eq!(import::obj::deserialize(b"v 0 0 0\n", &options), Err(import::ImportError::Codec(CodecError::Empty)));
    assert_eq!(import::obj::deserialize(b"v 0 0 0\nv 1 0 0\nv 0 1 0\nf 1 2 3\n", &ImportOptions { scale: 0.0, ..Default::default() }), Err(import::ImportError::Scale));
    assert_eq!(import::free_part_id(&document, "block"), "block-2");
    assert_eq!(import::free_part_id(&document, "lid"), "lid");

    let mut dangling = document.clone();
    dangling.placements[0].container_copy = 9;
    assert_eq!(export::obj::serialize(&dangling), Err(ExportError::Dangling { part_id: "block".into(), copy: 0 }));
    let mut linked = document.clone();
    linked.parts[0].shape = Shape3d::MeshChild { child: ArtifactChild { child_id: "c".into(), ..Default::default() } };
    assert_eq!(export::stl::serialize(&linked), Err(ExportError::MeshChild { id: "block".into() }));
    let mut huge = document.clone();
    huge.parts[0].quantity = u32::MAX;
    assert_eq!(export::report(&huge).map(|_| ()), Err(ExportError::Codec(CodecError::TooLarge)));
    let empty = Nest3dSnapshot::default();
    assert_eq!(export::report(&empty).unwrap().placed, 0);
    assert_eq!(export::csv::serialize(&empty, Locale::En).unwrap().lines().count(), 1);
    println!("harness ok");
}
'''


def build(folder):
    fixture = json.loads(fixture_path.read_text("utf-8"))
    checks = []
    for module, directory in EXAMPLES:
        asset = (subset / "📚️examples" / directory / "🖼️assets" / directory / "🗣️.dsl.semio").read_text("utf-8")
        checks.append(f"assert_eq!(examples::{module}::snapshot(), {document(parse(asset))});\n    assert_eq!(examples::{module}::PRIMARY_TEXT, examples::{module}::source().1);")
    checks.append("assert_eq!(examples::sources().len(), 3);")
    (folder / "snapshot.rs").write_text(stripped_snapshot(), "utf-8")
    root = "\n".join([
        "#![allow(dead_code, unused_imports)]",
        "extern crate self as semio_plugin;",
        "extern crate self as semio_ui_locale;",
        "pub struct ExampleSource(pub &'static str, pub &'static str);",
        "impl ExampleSource { pub fn new(id: &'static str, _: LocalizedLabel, text: &'static str, _: &'static str) -> Self { Self(id, text) } pub fn id(&self) -> &str { self.0 } }",
        "pub struct LocalizedLabel;",
        "impl LocalizedLabel { pub fn native(_: &str, _: &str) -> Self { Self } }",
        "mod schema { #[path = \"../snapshot.rs\"] pub mod snapshot; }",
        "mod io {",
        f"    #[path = \"{subset}/🚪️io/🧵️mesh-formats/🦀️.rs\"] pub mod mesh_formats;",
        f"    #[path = \"{subset}/🚪️io/📥️import/🦀️.rs\"] pub mod import;",
        f"    #[path = \"{subset}/🚪️io/📤️export/🦀️.rs\"] pub mod export;",
        "}",
        f"#[path = \"{subset}/📚️examples/🦀️.rs\"] mod examples;",
    ]) + MAIN.replace("__EXAMPLES__", "\n    ".join(checks)).replace("__FIXTURE__", document(fixture["document"]))
    (folder / "main.rs").write_text(root, "utf-8")
    return fixture


with tempfile.TemporaryDirectory() as temporary:
    folder = pathlib.Path(temporary)
    out = folder / "out"
    out.mkdir()
    (folder / "schema").mkdir()
    fixture = build(folder)
    subprocess.run(["rustc", "--edition", "2021", "--crate-name", "nest3d_io", str(folder / "main.rs"), "-o", str(folder / "harness")], check=True)
    subprocess.run([str(folder / "harness"), str(out)], check=True)
    golden = {name: (out / name).read_bytes().decode("utf-8") for name in ("obj", "stl", "csvEn", "csvDe", "json", "textEn", "textDe")}
    if "--write" in sys.argv:
        fixture["golden"] = golden
        fixture_path.write_text(json.dumps(fixture, indent=1, ensure_ascii=False) + "\n", "utf-8")
    else:
        assert fixture["golden"] == golden, "goldens differ"
    subprocess.run(["node", str(repo / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📤️export/🧪️tests/🔮️oracle/🟨️.mjs"), str(out)], check=True)
    print("goldens ok")
