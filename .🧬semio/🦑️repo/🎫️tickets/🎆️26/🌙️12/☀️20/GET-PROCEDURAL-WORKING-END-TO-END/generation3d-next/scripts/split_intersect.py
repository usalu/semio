import os, shutil
D = "/Users/ueli/Documents/semio/🧰️framework/🔨️modules/🧊️3d/📐️brep/💡️queries/✂️intersect"
B = "/private/tmp/claude-501/s/570836594161/scratchpad/backup-intersect-split"
shutil.copytree(D, B + "/✂️intersect")
L = D + "/🏄️surfaces"
def read(p): return open(p, encoding="utf-8").read()
def write(p, s):
    with open(p, "w", encoding="utf-8", newline="\n") as f: f.write(s)
def sub(s, a, b):
    assert s.count(a) == 1, (a, s.count(a))
    return s.replace(a, b)

root = read(D + "/🦀️.rs")
start = root.index("/// ⚖️ Allocation-free refusal")
end = root.index("pub use surface_surface::{")
refusals = root[start:end]

os.makedirs(L + "/📦️packages/🦀️rust")
for name in ("🏄️surface-surface", "🤝️intersection-numerics"):
    os.rename(D + "/" + name, L + "/" + name)

write(L + "/🦀️.rs", """//! 🏄️ Surface/surface intersection of the 3D boundary-representation kernel, with the numeric plumbing and the typed
//! refusals that every intersection kind shares. `semio-framework-3d-brep-intersect` sits on top and re-exports
//! all of it under its own paths.

// #region 🔖️Submodules

#[path = "🤝️intersection-numerics/🦀️.rs"]
pub mod intersection_numerics;
#[path = "🏄️surface-surface/🦀️.rs"]
pub mod surface_surface;

// #endregion 🔖️Submodules

// #region 🔖️Refusals

""" + refusals + "// #endregion 🔖️Refusals\n")

root = root[:start] + root[end:]
root = sub(root, '#[path = "🤝️intersection-numerics/🦀️.rs"]\nmod intersection_numerics;\n#[path = "🏄️surface-surface/🦀️.rs"]\npub mod surface_surface;\n',
    "use semio_framework_3d_brep_intersect_surfaces::intersection_numerics;\npub use semio_framework_3d_brep_intersect_surfaces::{surface_surface, EvaluationRefusal, LineIntersectionRefusal};\n")
root = sub(root, "submodules under this directory (one per intersection kind, plus an `intersection_numerics` numeric-plumbing\n//! module)",
    "submodules under this directory (one per intersection kind; surface/surface, the shared numeric plumbing and the\n//! refusals live in the lower crate `semio-framework-3d-brep-intersect-surfaces` in `🏄️surfaces`)")
write(D + "/🦀️.rs", root)

p = L + "/🤝️intersection-numerics/🦀️.rs"
s = read(p)
s = sub(s, "Numeric plumbing shared by [`super::curve_curve`], [`super::curve_surface`], and\n//! [`super::surface_surface`]:",
    "Numeric plumbing shared by the curve/curve and curve/surface intersections of\n//! `semio-framework-3d-brep-intersect` and by [`super::surface_surface`]:")
s = sub(s, "full multiplicity at every interior break) — the seed decomposition [`super::curve_surface`]'s\n/// and [`super::curve_curve`]'s general paths",
    "full multiplicity at every interior break) — the seed decomposition the curve/surface\n/// and curve/curve general paths")
for fn in ("finite_surface_domain", "line_domain_against_surface", "curve_to_bezier_segments"):
    s = sub(s, "pub(super) fn %s(" % fn, "pub fn %s(" % fn)
write(p, s)

p = D + "/🧪️tests/🥣️companion/🦀️.rs"
write(p, sub(read(p), '"../../🏄️surface-surface/', '"../../🏄️surfaces/🏄️surface-surface/'))

p = D + "/📦️packages/🦀️rust/Cargo.toml"
s = read(p)
s = sub(s, "semio-framework-3d-brep-representation.workspace = true\n\n[dev-dependencies]", "semio-framework-3d-brep-representation.workspace = true\nsemio-framework-3d-brep-intersect-surfaces.workspace = true\n\n[dev-dependencies]")
s = sub(s, "semio-framework-geometry.workspace = true\n", "")
write(p, s)

write(L + "/📦️packages/🦀️rust/Cargo.toml", """[package]
workspace = "../../../../../../../.."
name = "semio-framework-3d-brep-intersect-surfaces"
version.workspace = true
edition.workspace = true
rust-version.workspace = true
description = "Surface/surface intersection, shared numerics and typed refusals of the 3D boundary-representation intersection"

[lints]
workspace = true

[package.metadata.semio]
role = "framework"

[lib]
path = "../../🦀️.rs"

[dependencies]
semio-framework-3d-brep-vector.workspace = true
semio-framework-3d-brep-surface.workspace = true
semio-framework-3d-brep-curve.workspace = true
semio-framework-3d-brep-representation.workspace = true

[dev-dependencies]
serde_json.workspace = true
semio-framework-async-macros.workspace = true
semio-framework-geometry.workspace = true
""")
