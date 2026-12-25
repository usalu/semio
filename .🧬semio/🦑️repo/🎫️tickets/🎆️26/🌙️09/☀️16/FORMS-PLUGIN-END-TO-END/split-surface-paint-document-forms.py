"""✂️ Splits the document records and the retained compositor of surface paint into their own crates.
Adapted from split-surface-paint-2026-12-24.py of the raster ticket (without its stroke crate and layer styles); run once on the frozen build copy."""
import json, os, re, sys

os.chdir('/private/tmp/claude-501/formsapp')
PAINT = "🧰️framework/🔨️modules/🗺️surface/🎨️paint"


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def write(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


def edit(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    assert found == count, (path, old, found)
    write(path, text.replace(old, new))


def cut(text, start, end):
    a, b = text.index(start), text.index(end)
    return text[:a] + text[b:], text[a:b]


def p(path):
    return PAINT + "/" + path


compositing = read(p("🧩️compositing/🦀️.rs"))
document = read(p("📄️document-json/🦀️.rs"))
errors_and_pixels = read(p("⚠️errors-and-pixels/🦀️.rs"))

compositing, conversion = cut(compositing, "fn transform(value:&TransformJson)", "fn same_transform(")
conversion = conversion.replace("pub(super) fn layers(source:&[LayerNodeJson])", "fn stack_layers(source:&[LayerNodeJson])")
conversion = conversion.replace("visit(source,0,&mut 0)", "visit(source,0,&mut 0)", 1)

errors, pixels = errors_and_pixels.split("// #region 🔖️Pixels") if "// #region 🔖️Pixels" in errors_and_pixels else (None, None)
assert errors is not None
errors = errors[errors.index("//#region ⚠️ Errors"):]
errors = "//! ⚠️ The surface paint error and its conversions.\n\n" + errors.replace("//#region ⚠️ Errors\n", "").replace("//#endregion ⚠️ Errors\n", "").rstrip() + "\n"
write(p("📄️document-json/⚠️errors/🦀️.rs"), errors)
write(p("🏁️checkerboard/🦀️.rs"), "//! 🏁️ The checkerboard and test-only brightness and blur pixel helpers of surface paint. See [`super`].\n\n// #region 🔖️Pixels" + pixels)
os.remove(p("⚠️errors-and-pixels/🦀️.rs"))
os.rmdir(p("⚠️errors-and-pixels"))

document = document.replace("//! 📄️ Document records of surface paint: the layer, transform, mask and document wire records, the layer node and mask state and the document parser. See [`super`].",
    "//! 📄️ Document records of surface paint: the layer, transform, mask and document wire records, the layer node and mask state, the compositor stack they describe and the document parser.")
header_old = "use super::*;\n"
assert header_old in document
document = document.replace(header_old, """use canvas::{Affine,BlendMode};
use semio_framework_pixels::compositing::{layers::{RasterStackContent,RasterStackLayer,RasterStackMask,RasterStackTransform},CompositeBlend};
use serde::Deserialize;
use std::sync::Arc;

#[path = "⚠️errors/🦀️.rs"]
mod errors;
pub use errors::FrameworkSurfacePaintError;
""")
document = document.replace("pub(super) ", "pub ")
assert "compositing::layers(&doc.layers)" in document
document = document.replace("compositing::layers(&doc.layers)", "stack_layers(&doc.layers)")
document = document.replace("fn parse_mask(descriptor:MaskJson", conversion + "fn parse_mask(descriptor:MaskJson")
document = document.replace("pub fn blend_from_str", "/// 🎨️ The blend mode a document names, normal for an unknown one.\npub fn blend_from_str")
write(p("📄️document-json/🦀️.rs"), document)

header_old = compositing[compositing.index("use super::*;\n"):compositing.index("const TURN_WORK")]
new_header = header_old.replace("use super::*;\n", "use canvas::RasterImage;\n").replace("use std::collections::BTreeMap;\n", "use std::collections::{BTreeMap,HashMap};\nuse std::sync::Arc;\n")
compositing = compositing.replace(header_old, new_header)
compositing = compositing.replace("pub(super) ", "pub ")
compositing = compositing.replace("pub struct Revision {", "struct Revision {")
compositing = compositing.replace("RasterHost::layer_pixel_buffer_key(", "layer_pixel_buffer_key(")
compositing = compositing.replace("const TURN_WORK", "/// 🔑️ The buffer of a pixel layer that names no image.\npub fn layer_pixel_buffer_key(id:&str)->String{format!(\"layer:{id}\")}\n\nconst TURN_WORK")
compositing = compositing.replace("//! 🧩️ Retained document composites shared by browser and native raster surfaces.", "//! 🧩️ Retained document composites shared by browser and native raster surfaces.")
write(p("🧩️compositing/🦀️.rs"), compositing)

edit(p("🖥️raster-host/🦀️.rs"), "    pub(super) fn layer_pixel_buffer_key(id: &str) -> String { format!(\"layer:{id}\") }\n\n", "")
lib = p("🦀️.rs")
edit(lib, '#[path = "🧩️compositing/🦀️.rs"]\nmod compositing;\n', "use semio_framework_surface_paint_compositing::{layer_pixel_buffer_key,RetainedComposite,View,FRAME_COMPOSITE_STEPS,SCENE_COMPOSITE_STEPS};\n")
edit(lib, '#[path = "📄️document-json/🦀️.rs"]\nmod document_json;\nuse document_json::*;\n\n#[path = "⚠️errors-and-pixels/🦀️.rs"]\nmod errors_and_pixels;\npub use errors_and_pixels::*;\n',
     'use semio_framework_surface_paint_document::*;\npub use semio_framework_surface_paint_document::FrameworkSurfacePaintError;\n\n#[path = "🏁️checkerboard/🦀️.rs"]\nmod checkerboard;\nuse checkerboard::*;\n')
moved_roots = {p("🧩️compositing/🦀️.rs"), p("📄️document-json/🦀️.rs")}
for folder, _, files in os.walk(PAINT):
    for name in files:
        path = os.path.join(folder, name)
        if not name.endswith(".rs") or path in moved_roots:
            continue
        text = read(path)
        new = re.sub(r"(?:RasterHost|Self)::layer_pixel_buffer_key\(", "layer_pixel_buffer_key(", text)
        for item in ["RetainedComposite", "View", "SCENE_COMPOSITE_STEPS", "FRAME_COMPOSITE_STEPS"]:
            new = re.sub(r"(?<![:\w])compositing::" + item + r"\b", item, new)
        if new != text:
            write(path, new)
            print("callers:", path)

edit(p("✍️gesture/🦀️.rs"), "use super::{affine_from_json,", "use super::{affine_from_json,layer_pixel_buffer_key,")
for path in ["✍️gesture/⏳️settling/🦀️.rs", "✍️gesture/👣️retouch-preview/🦀️.rs"]:
    edit(p(path), "use super::super::{LayerNode,RasterHost};", "use super::super::{layer_pixel_buffer_key,LayerNode,RasterHost};")

PIXELS = 'semio-framework-pixels = { path = "../../../../../🔲️pixels/📦️packages/🦀️rust" }'
CANVAS = 'canvas = { path = "../../../../../🖼️canvas/📦️packages/🦀️rust", package = "semio-framework-canvas" }'
VALUE = 'semio-framework-value = { path = "../../../../../🌱️value/📦️packages/🦀️rust" }'
SERDE = 'serde = { version = "1.0.219", features = ["derive"] }'
JSON = 'serde_json = "1.0.140"'
CRATES = [("📄️document-json", "document", "Surface paint: document wire records, the layer tree, its compositor stack and the paint error", [CANVAS, PIXELS, VALUE, SERDE, JSON]),
          ("🧩️compositing", "compositing", "Surface paint: retained document composites over a layer stack and its image buffers", [CANVAS, PIXELS, VALUE, JSON])]
for folder, short, description, dependencies in CRATES:
    base = p(folder + "/📦️packages/🦀️rust")
    write(base + "/Cargo.toml", f'''[package]
workspace = "../../../../../.."
name = "semio-framework-surface-paint-{short}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "{description}"

[package.metadata.semio]
role = "framework"
id = "surface-paint-{short}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + "\n".join(dependencies) + "\n")
    write(base + "/📋️project.json", json.dumps({"name": f"@semio-tech/framework-surface-paint-{short}-rs", "tags": ["scope:framework", "language:rust"]}, indent=2) + "\n")

own = p("📦️packages/🦀️rust/Cargo.toml")
keys = 'semio-framework-surface-paint-pixel-keys = { path = "../../🎹️pixel-keys/📦️packages/🦀️rust" }\n'
edit(own, keys, keys + "".join(f'semio-framework-surface-paint-{short} = {{ path = "../../{folder}/📦️packages/🦀️rust" }}\n' for folder, short, _, _ in CRATES))
anchor = '    "🔨️modules/🗺️surface/🎨️paint/📦️packages/🦀️rust",\n'
edit("🧰️framework/Cargo.toml", anchor, anchor + "".join(f'    "🔨️modules/🗺️surface/🎨️paint/{folder}/📦️packages/🦀️rust",\n' for folder, _, _, _ in CRATES))
