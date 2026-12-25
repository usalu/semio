#!/usr/bin/env python3
"""✂️ Splits semio-framework-3d and semio-framework-3d-mesh-document below the admission limits. Run once: split-3d-crates.py <workspace root>."""
import json, os, re, sys

APP = sys.argv[1]
M3 = "🧰️framework/🔨️modules/🧊️3d"
MESH = M3 + "/🥽️mesh"
OPS = MESH + "/🎛️operations"
MOD = MESH + "/🛠️modeling"
DOC = MESH + "/📄️document"
SURF = MESH + "/🎨️surface"
P = "📦️packages/🦀️rust"


def path(rel):
    return os.path.join(APP, rel)


def read(rel):
    with open(path(rel), encoding="utf-8") as handle:
        return handle.read()


def write(rel, text):
    os.makedirs(os.path.dirname(path(rel)), exist_ok=True)
    with open(path(rel), "w", encoding="utf-8") as handle:
        handle.write(text)


def sub(rel, old, new, count=1):
    text = read(rel)
    assert text.count(old) >= 1, (rel, old)
    write(rel, text.replace(old, new, count))


def cut(text, start, end):
    """Removes [start, end) and returns (rest, removed)."""
    a, b = text.index(start), text.index(end)
    assert a < b, (start, end)
    return text[:a] + text[b:], text[a:b]


def widen(rel):
    text = read(rel)
    write(rel, re.sub(r"\bpub\((?:super|crate)\) ", "pub ", text))


def dep(target, source):
    return os.path.relpath(path(target), path(source))


def manifest(directory, name, description, lib, deps, extra=""):
    lines = ["[package]", f'workspace = "{dep("🧰️framework", directory)}"', f'name = "{name}"', "version.workspace = true", "edition.workspace = true",
             "rust-version.workspace = true", f'description = "{description}"', "", "[lints]", "workspace = true", "", "[package.metadata.semio]",
             'role = "framework"', "", "[package.metadata.semio.rust-source-boundary]", "maxSourceBytes = 262144", "maxSourceFiles = 32",
             "maxActiveLines = 4000", "", "[lib]", f'path = "{lib}"', "", "[dependencies]"]
    for key, target in deps:
        lines.append(f"{key}.workspace = true" if target is None else f'{key} = {{ path = "{dep(target, directory)}" }}')
    write(directory + "/Cargo.toml", "\n".join(lines) + "\n" + extra)


CONTRACT = ("semio-framework-3d-mesh-contract", MESH + "/🧬️contract/" + P)
DOCUMENT = ("semio-framework-3d-mesh-document", DOC + "/" + P)
RECON = ("semio-framework-3d-mesh-reconstruction", MOD + "/🔁️reconstruction/" + P)
VALUE = ("semio-framework-value", None)
ENGINE = ("semio-framework-mesh-engine", None)
DERIVE = ("semio-framework-value-derive", "🧰️framework/🔨️modules/🌱️value/✨️derive/" + P)

INERTIA_DIR = M3 + "/🛞️inertia/" + P
TRI_DIR = DOC + "/🔺️polygon-triangulation/" + P
CHARTS_DIR = SURF + "/📐️charts/" + P
SHELLS_DIR = MOD + "/🐚️shells/" + P
KERNEL_DIR = OPS + "/🫀️kernel/" + P
OPS_DIR = OPS + "/" + P
INERTIA = ("semio-framework-3d-inertia", INERTIA_DIR)
TRI = ("semio-framework-3d-mesh-triangulation", TRI_DIR)
CHARTS = ("semio-framework-3d-mesh-charts", CHARTS_DIR)
SHELLS = ("semio-framework-3d-mesh-modeling-shells", SHELLS_DIR)
KERNEL = ("semio-framework-3d-mesh-operations-kernel", KERNEL_DIR)
OPERATIONS = ("semio-framework-3d-mesh-operations", OPS_DIR)

inertia = M3 + "/🛞️inertia/🦀️.rs"
sub(inertia, "/// 🎡", "extern crate semio_framework_value_derive as value_derive;\n\n/// 🎡")
manifest(INERTIA_DIR, INERTIA[0], "Symmetric 3x3 eigen solver, principal inertia and parallel-axis algebra", "../../🦀️.rs",
         [VALUE, DERIVE], '\n[dev-dependencies]\nparry3d = "0.17"\n')

triangulation = DOC + "/🔺️polygon-triangulation/🦀️.rs"
sub(triangulation, "use super::*;", "use semio_framework_3d_mesh_contract::{MeshKernelError, MeshResult, Vec3};")
widen(triangulation)
manifest(TRI_DIR, TRI[0], "Newell normals and polygon triangulation with holes", "../../🦀️.rs", [CONTRACT, ENGINE])

document = DOC + "/🦀️.rs"
sub(document, '#[path = "../../🛞️inertia/🦀️.rs"]\npub mod inertia;', "pub use semio_framework_3d_inertia as inertia;")
sub(document, '#[path = "🔺️polygon-triangulation/🦀️.rs"]\nmod polygon_triangulation;\n', "")
text = read(document).replace("use polygon_triangulation::{", "use semio_framework_3d_mesh_triangulation::{")
write(document, text)
sub(DOC + "/" + P + "/Cargo.toml", "semio-framework-3d-mesh-contract = ",
    f'semio-framework-3d-inertia = {{ path = "{dep(INERTIA_DIR, DOC + "/" + P)}" }}\n'
    f'semio-framework-3d-mesh-charts = {{ path = "{dep(CHARTS_DIR, DOC + "/" + P)}" }}\n'
    f'semio-framework-3d-mesh-triangulation = {{ path = "{dep(TRI_DIR, DOC + "/" + P)}" }}\n'
    "semio-framework-3d-mesh-contract = ")

unwrap = SURF + "/🗺️unwrap/🦀️.rs"
text = read(unwrap)
text, algebra = cut(text, "type Complex = [f64; 2];", "/// 📐️ The smallest cosine")
text, triangle = cut(text, "#[derive(semio_framework_value::RetireOwned)]\nstruct Triangle {", "#[derive(semio_framework_value::RetireOwned)]\nstruct Build {")
text, solve = cut(text, "#[derive(semio_framework_value::RetireOwned)]\nstruct Solve {", "#[derive(semio_framework_value::RetireOwned)]\nstruct Item {")
text, rectangles = cut(text, "/// 📐️ Twice-halved signed area", "/// 🪞️ The coordinates of an island")
weights = text[text.index("/// 🧮️ The complex conformal weights"):text.index("impl Solve {")]
implementation = text[text.index("impl Solve {"):]
tail = implementation[implementation.index("\n}\n") + 3:]
implementation = implementation[:implementation.index("\n}\n") + 3]
text = text[:text.index("/// 🧮️ The complex conformal weights")].rstrip() + "\n" + tail
text = text.replace("use std::collections::BTreeMap;\n", "use semio_framework_3d_mesh_charts::{area, bounds, centre, conformal_weights, lowest_place, raise, smallest_rectangle, Complex, Solve, Triangle};\nuse std::collections::BTreeMap;\n", 1)
write(unwrap, text)
algebra = algebra.replace("type Complex", "/// 🔢️ A complex number or a point of the texture plane.\npub type Complex", 1)
triangle = triangle.replace("struct Triangle", "pub struct Triangle")
for field in ("corners", "weights", "points"):
    triangle = triangle.replace(f"\n    {field}:", f"\n    pub {field}:")
solve = solve.replace("struct Solve", "pub struct Solve")
for field in ("triangles", "x", "iterations", "limit"):
    solve = solve.replace(f"\n    {field}:", f"\n    pub {field}:")
for name in ("new", "advance", "coordinates"):
    implementation = implementation.replace(f"\n    fn {name}(", f"\n    pub fn {name}(")
free = rectangles + weights
for name in ("area", "bounds", "centre", "smallest_rectangle", "lowest_place", "raise", "conformal_weights"):
    free = free.replace(f"\nfn {name}(", f"\npub fn {name}(").replace(f"fn {name}(", f"pub fn {name}(", 1).replace("pub pub ", "pub ")
write(SURF + "/📐️charts/🦀️.rs",
      "//! 📐️ Plane chart mathematics of texture unwrapping: the budgeted least squares conformal solve, smallest rectangles and the skyline packer.\n//!\n"
      "//! 🔗️ [Least squares conformal maps](https://doi.org/10.1145/566654.566590) · [Skyline packing](https://github.com/juj/RectangleBinPack)\n\n"
      "use semio_framework_3d_mesh_contract::Vec3;\n\n"
      "/// 📦️ The most elements one unit of surface work visits.\npub const CHUNK: usize = 256;\n\n"
      + algebra.rstrip() + "\n\n" + triangle.rstrip() + "\n\n" + solve.rstrip() + "\n\n" + free.rstrip() + "\n\n" + implementation)
manifest(CHARTS_DIR, CHARTS[0], "Budgeted conformal chart solve and skyline packing in the texture plane", "../../🦀️.rs", [CONTRACT, VALUE])
sub(SURF + "/🦀️.rs", "const CHUNK: usize = 256;", "use semio_framework_3d_mesh_charts::CHUNK;")

shells = [MOD + "/🎈️inflate-orient-and-fill-holes/🦀️.rs", MOD + "/🎈️inflate-orient-and-fill-holes/🔃️flip/🦀️.rs",
          MOD + "/🌉️bridge/🦀️.rs", MOD + "/📏️boundary-extrude/🦀️.rs"]
for rel in shells:
    widen(rel)
modeling = MOD + "/🦀️.rs"
text = read(modeling)
text, retire = cut(text, "impl semio_framework_value::retirement::RetireOwned for Inflate {", "impl semio_framework_value::retirement::RetireOwned for LoopCut {")
for block in ('#[path = "🎈️inflate-orient-and-fill-holes/🦀️.rs"]\nmod inflate_orient_and_fill_holes;\nuse inflate_orient_and_fill_holes::{FillHoles, Inflate, Orient};\n',
              '#[path="🌉️bridge/🦀️.rs"]\nmod bridge;\nuse bridge::Bridge;\n',
              '#[path="📏️boundary-extrude/🦀️.rs"]\nmod boundary_extrude;\nuse boundary_extrude::BoundaryExtrude;\n'):
    assert block in text, block
    text = text.replace(block, "")
text = text.replace("use semio_framework_3d_mesh_clipping::MeshClipJob;\n",
                    "use semio_framework_3d_mesh_clipping::MeshClipJob;\nuse semio_framework_3d_mesh_modeling_shells::{BoundaryExtrude,Bridge,FillHoles,Inflate,Orient};\n")
write(modeling, text)
write(MOD + "/🐚️shells/🦀️.rs",
      "//! 🐚️ Shell work records: inflate, orient, fill holes, bridge and boundary extrude with their budgeted stepping.\n\n"
      "use semio_framework_3d_mesh_document::*;\n"
      "use semio_framework_3d_mesh_reconstruction::{MeshSourceSnapshot as Snapshot,MeshTopologyBuild as Build,MeshSourceRemap as SourceAttributeRemap};\n"
      "use semio_framework_3d_mesh_contract::{MeshPolygonSoup as Soup,MeshSourceVertex as SourceVertex};\n"
      "use semio_framework_value::retained_clone::{RetainedCloneGrant,RetainedCloneProgress};\n\n"
      '#[path = "../🎈️inflate-orient-and-fill-holes/🦀️.rs"]\nmod inflate_orient_and_fill_holes;\n'
      "pub use inflate_orient_and_fill_holes::{FillHoles, Inflate, Orient, ShellWinding};\n\n"
      '#[path = "../🌉️bridge/🦀️.rs"]\nmod bridge;\npub use bridge::Bridge;\n\n'
      '#[path = "../📏️boundary-extrude/🦀️.rs"]\nmod boundary_extrude;\npub use boundary_extrude::BoundaryExtrude;\n\n' + retire.rstrip() + "\n")
manifest(SHELLS_DIR, SHELLS[0], "Retained inflate, orientation, hole filling, bridge and boundary extrude work", "../../🦀️.rs",
         [CONTRACT, DOCUMENT, RECON, VALUE, ENGINE])
sub(MOD + "/🔬️inspection/🦀️.rs", "use super::inflate_orient_and_fill_holes::ShellWinding;", "use semio_framework_3d_mesh_modeling_shells::ShellWinding;")

operations = OPS + "/🦀️.rs"
text = read(operations)
text, selection = cut(text, "//#region 🔖️Selection", "/// 🎯️ The vertices a selection names")
text, faults = cut(text, "/// 🎯️ The vertices a selection names", "//#region 🔖️Elements")
text, tests = cut(text + "\x00", "//#region 🧪️Tests", "\x00")
text = text.replace("\x00", "").rstrip() + "\n"
for block in ('#[path = "⛽️stepping/🦀️.rs"]\nmod stepping;\n', '#[path = "🧱️polygon/🦀️.rs"]\nmod polygon;\n', '#[path = "🧊️primitives/🦀️.rs"]\nmod primitives;\n',
              "pub use primitives::{primitive, PrimitiveKind, PrimitiveParams};\n", "pub use stepping::{Fuel, Stepped, FUEL_CHUNK};\n"):
    assert block in text, block
    text = text.replace(block, "")
text = text.replace("use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, MeshModelingStep, VertexId};",
                    "use semio_framework_3d_mesh_document::{EdgeId, HalfedgeMesh};\nuse semio_framework_3d_mesh_operations_kernel::{finite, polygon, positive, stepping, stepping_normals};\n"
                    "pub use semio_framework_3d_mesh_operations_kernel::{selected_faces, selected_vertices, Fuel, MeshEdit, MeshFault, MeshOperationResult, MeshSelection, Stepped, FUEL_CHUNK, MAXIMUM_FACES};")
write(operations, text)
for name in ("stepping_normals", "finite", "positive"):
    faults = faults.replace(f"async fn {name}(", f"pub async fn {name}(").replace(f"\nfn {name}(", f"\npub fn {name}(")
faults = faults.replace("\npub fn finite(", "\n/// 🔢️ Refuses a parameter that is not a finite number.\npub fn finite(")
faults = faults.replace("\npub fn positive(", "\n/// ➕️ Refuses a parameter that is not a positive finite number.\npub fn positive(")
write(OPS + "/🫀️kernel/🦀️.rs",
      "//! 🫀️ What every mesh editing operation shares: selections, faults, the budgeted stepping fuel and the provenance-keeping polygon view.\n\n"
      "use semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, MeshModelingStep, VertexId};\n\n"
      '#[path = "../⛽️stepping/🦀️.rs"]\npub mod stepping;\n#[path = "../🧱️polygon/🦀️.rs"]\npub mod polygon;\n\n'
      "use polygon::Poly;\npub use stepping::{Fuel, Stepped, FUEL_CHUNK};\n\n" + selection + faults.rstrip() + "\n")
polygon, stepping = OPS + "/🧱️polygon/🦀️.rs", OPS + "/⛽️stepping/🦀️.rs"
widen(polygon)
widen(stepping)
text = read(stepping)
text, _ = cut(text + "\x00", "#[cfg(test)]\n#[path = \"🧪️tests/🦀️.rs\"]", "\x00")
write(stepping, text.replace("\x00", "").rstrip() + "\n")
stepping_tests = OPS + "/⛽️stepping/🧪️tests/🦀️.rs"
sub(stepping_tests, "use super::super::{decimate,", "use super::{decimate,")
sub(stepping_tests, "use super::{Stepped, FUEL_CHUNK};", "use super::{Stepped, FUEL_CHUNK};")
manifest(KERNEL_DIR, KERNEL[0], "Selections, faults, stepping fuel and the polygon view of mesh editing operations", "../../🦀️.rs", [DOCUMENT, VALUE])
manifest(OPS_DIR, OPERATIONS[0], "Pure mesh editing operations over selections", "../../🦀️.rs", [CONTRACT, DOCUMENT, KERNEL, VALUE])
write(OPS + "/🔗️assembly/🦀️.rs",
      "//! 🔗️ The public mesh operations: the pure editing operations and the primitives, which run on the retained modeling jobs of this crate.\n\n"
      "pub use semio_framework_3d_mesh_operations::*;\nuse semio_framework_3d_mesh_operations_kernel::positive;\n\n"
      '#[path = "../🧊️primitives/🦀️.rs"]\nmod primitives;\npub use primitives::{primitive, PrimitiveKind, PrimitiveParams};\n\n'
      "#[cfg(test)]\nuse semio_framework_3d_mesh_document::{EdgeId, FaceId, HalfedgeMesh, VertexId};\n"
      "#[cfg(test)]\nuse semio_framework_3d_mesh_operations_kernel::polygon;\n\n"
      '#[cfg(test)]\n#[path = "../🧪️tests/🦀️.rs"]\nmod tests;\n#[cfg(test)]\n#[path = "../⛽️stepping/🧪️tests/🦀️.rs"]\nmod stepping_tests;\n')
sub(MESH + "/🦀️.rs", '#[path = "🎛️operations/🦀️.rs"]', '#[path = "🎛️operations/🔗️assembly/🦀️.rs"]')

crate = M3 + "/" + P
added = "".join(f'{name} = {{ path = "{dep(directory, crate)}" }}\n' for name, directory in (SHELLS, KERNEL, OPERATIONS))
sub(crate + "/Cargo.toml", "semio-framework-3d-brep-vector.workspace = true\n", added + "semio-framework-3d-brep-vector.workspace = true\n")

NEW = [INERTIA, TRI, CHARTS, SHELLS, KERNEL, OPERATIONS]
members = "".join(f'    "{os.path.relpath(path(directory), path("🧰️framework"))}",\n' for _, directory in NEW)
sub("🧰️framework/Cargo.toml", '    "🔨️modules/🧊️3d/📦️packages/🦀️rust",\n', '    "🔨️modules/🧊️3d/📦️packages/🦀️rust",\n' + members)

commands = M3 + "/🧪️tests/🔬️rust-package-commands/🟦️.ts"
sub(commands, '"semio-framework-3d", ', '"semio-framework-3d", ' + "".join(f'"{name}", ' for name, _ in NEW))

owners = read("📋️build-owners.json")
rows = json.loads(owners)
def find(node):
    if isinstance(node, list):
        if any(isinstance(row, dict) and row.get("name") == "semio-framework-3d-rigid" for row in node):
            return node
        node = dict(enumerate(node))
    if isinstance(node, dict):
        for value in node.values():
            found = find(value)
            if found is not None:
                return found
    return None
for name, directory in NEW:
    anchor = '    {\n      "name": "semio-framework-3d-mesh-reconstruction",'
    anchor = next(a for a in (anchor, anchor.replace("    ", "  ", 1)) if a in owners)
    row = json.dumps({"name": name, "root": directory, "manifest": directory + "/Cargo.toml", "packages": []}, ensure_ascii=False, indent=2)
    owners = owners.replace(anchor, "\n".join("    " + line for line in row.split("\n")) + ",\n" + anchor, 1)
json.loads(owners)
write("📋️build-owners.json", owners)

packaging = MESH + "/🧪️tests/📦️targets/🧪️packaging/🧪️.json"
table = json.loads(read(packaging))
by_name = {row["name"]: row for row in table["packages"]}
original = read(packaging)
def production(name, additions):
    global original
    block = original[original.index(f'"name": "{name}",'):]
    block = block[:block.index('"development"')]
    updated = block.replace('"production": [\n', '"production": [\n' + "".join(f'        "{entry}",\n' for entry in additions), 1)
    original = original.replace(block, updated, 1)
production("semio-framework-3d", [SHELLS[0], KERNEL[0], OPERATIONS[0]])
production("semio-framework-3d-mesh-document", [INERTIA[0], CHARTS[0], TRI[0]])
def names(deps):
    return [name for name, _ in deps]
entries = [(INERTIA, names([VALUE, DERIVE]), ["parry3d"]), (TRI, names([CONTRACT, ENGINE]), []), (CHARTS, names([CONTRACT, VALUE]), []),
           (SHELLS, names([CONTRACT, DOCUMENT, RECON, VALUE, ENGINE]), []), (KERNEL, names([DOCUMENT, VALUE]), []),
           (OPERATIONS, names([CONTRACT, DOCUMENT, KERNEL, VALUE]), [])]
added = ""
for (name, directory), prod, devel in entries:
    row = json.dumps({"name": name, "directory": os.path.relpath(path(directory), path(M3)), "production": prod, "development": devel}, ensure_ascii=False, indent=2)
    added += "\n".join("    " + line for line in row.split("\n")) + ",\n"
original = original.replace('"packages": [\n', '"packages": [\n' + added, 1)
json.loads(original)
write(packaging, original)
print("ok", [name for name, _ in NEW])
