"""✂️ Re-cuts surface paint in a clone of the sources into its document, compositing and stroke crates.
usage: python3 split-surface-paint-2026-12-24.py <clone root>; every edit asserts its anchor."""
import json, os, re, sys

os.chdir(sys.argv[1])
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
header_old = "use super::*;\n" + ("use semio_framework_pixels_layer_style::LayerStyle;\nuse std::collections::BTreeMap;\n" if "LayerStyle;" in document else "")
assert header_old in document
HAS_STYLE = "LayerStyle" in document
document = document.replace(header_old, """use canvas::{Affine,BlendMode};
use semio_framework_pixels::compositing::{layers::{RasterStackContent,RasterStackLayer,RasterStackMask,RasterStackTransform},CompositeBlend};
use semio_framework_pixels_layer_style::LayerStyle;
use serde::Deserialize;
use std::collections::BTreeMap;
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

gesture = read(p("✍️gesture/🦀️.rs"))
gesture, stream_types = cut(gesture, "#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum PaintTarget", "pub(super) struct PaintGesture")
start = gesture.index("impl PaintEditCommand {")
command_impl = gesture[start:]
gesture = gesture[:start].rstrip() + "\n"
start = gesture.index("\n/// ✉️ The bytes a retouch path may take")
end = gesture.index("impl PaintGesture {")
retouch_bytes = gesture[start:end]
gesture = gesture[:start] + "\n" + gesture[end:]
for old in ['#[path = "🖌️live-stroke/🦀️.rs"]\npub(super) mod live_stroke;\n', '#[path = "📌️held-previews/🦀️.rs"]\npub(super) mod held_previews;\n', '#[path = "📮️resend/🦀️.rs"]\npub(super) mod resend;\n', '#[path = "🪢️compaction/🦀️.rs"]\nmod compaction;\n']:
    assert old in gesture, old
    gesture = gesture.replace(old, "")
gesture = gesture.replace("use std::sync::atomic::{AtomicU64,Ordering};\n", """use std::sync::atomic::{AtomicU64,Ordering};
use semio_framework_surface_paint_stroke::{compaction::{self,RETOUCH_PATH_BYTES},live_stroke,EditParams,PaintEditCommand,PaintTarget};
""")
if "RETOUCH_PATH_BYTES" not in gesture.split("use semio_framework_surface_paint_stroke", 1)[1].split("\n", 1)[1]:
    gesture = gesture.replace("compaction::{self,RETOUCH_PATH_BYTES}", "compaction")
write(p("✍️gesture/🦀️.rs"), gesture)

stroke_types = stream_types.replace("pub struct PaintEditCommand {\n    pub layer_id:String,\n    target:PaintTarget,", "pub struct PaintEditCommand {\n    pub layer_id:String,\n    pub target:PaintTarget,")
assert "pub target:PaintTarget" in stroke_types
write(p("✍️gesture/🧾️edit/🦀️.rs"), """//! 🧾️ The paint edit a stroke or a click becomes, and what a surface keeps of it until the guest contains it: the live
//! tiles, the held previews, the edits it may send again and the compaction of a long retouch path.
use semio_framework_surface_paint_pixel_keys::STROKE_POINT_CAP;

#[path = "../🖌️live-stroke/🦀️.rs"]
pub mod live_stroke;
#[path = "../📌️held-previews/🦀️.rs"]
pub mod held_previews;
#[path = "../📮️resend/🦀️.rs"]
pub mod resend;
#[path = "../🪢️compaction/🦀️.rs"]
pub mod compaction;

""" + stroke_types.rstrip() + "\n\n" + command_impl.rstrip() + "\n")

edit(p("✍️gesture/🪢️compaction/🦀️.rs"), "use super::RETOUCH_PATH_BYTES;\n", "")
edit(p("✍️gesture/🪢️compaction/🦀️.rs"), "/// 📐️ The farthest", retouch_bytes.strip().replace("pub(super) const", "pub const") + "\n\n/// 📐️ The farthest")
edit(p("✍️gesture/🖌️live-stroke/🦀️.rs"), "use super::super::RasterImage;\n", "use canvas::RasterImage;\n")
for path in ["✍️gesture/🪢️compaction/🦀️.rs", "✍️gesture/🖌️live-stroke/🦀️.rs", "✍️gesture/📌️held-previews/🦀️.rs", "✍️gesture/📌️held-previews/🩹️patch/🦀️.rs", "✍️gesture/📮️resend/🦀️.rs"]:
    write(p(path), read(p(path)).replace("pub(crate) ", "pub "))

tools = read(p("🖌️pixel-tools/🦀️.rs"))
start = tools.index("pub(super) fn gradient_color(")
doc = start
while True:
    previous = tools.rfind("\n", 0, doc - 1) + 1
    if not tools[previous:doc].startswith("///"):
        break
    doc = previous
colour = tools[doc:].rstrip() + "\n"
assert colour.count("\n}\n") == 1, colour
tools = tools[:doc].rstrip() + "\n"
tools = tools.replace("use super::gesture::{live_stroke::{LiveInk, LiveStroke}, local_point, PaintGesture};\n", "use super::gesture::{local_point, PaintGesture};\nuse semio_framework_surface_paint_stroke::{held_previews::patch::gradient_color, live_stroke::{LiveInk, LiveStroke}};\n")
assert "semio_framework_surface_paint_stroke" in tools
write(p("🖌️pixel-tools/🦀️.rs"), tools)
patch = p("✍️gesture/📌️held-previews/🩹️patch/🦀️.rs")
edit(patch, "super::super::super::pixel_tools::gradient_color(", "gradient_color(")
write(patch, read(patch).rstrip() + "\n\n" + colour.replace("pub(super) fn", "pub fn"))

settling = p("✍️gesture/⏳️settling/🦀️.rs")
edit(settling, "use super::held_previews::{patch::{Gradient,Patch,PatchPixels},Held,HeldPreviews,LayerPicture};\nuse super::live_stroke::LiveStroke;\nuse super::resend::{Resends,Style};\n",
     "use semio_framework_surface_paint_stroke::held_previews::{patch::{Gradient,Patch,PatchPixels},Held,HeldPreviews,LayerPicture};\nuse semio_framework_surface_paint_stroke::live_stroke::LiveStroke;\nuse semio_framework_surface_paint_stroke::resend::{Resends,Style};\n")
edit(settling, "use super::{EditParams,PaintEditCommand,PaintGesture,PaintTarget};\n", "use super::PaintGesture;\nuse semio_framework_surface_paint_stroke::{EditParams,PaintEditCommand,PaintTarget};\n")
write(settling, read(settling).replace("super::held_previews::", "semio_framework_surface_paint_stroke::held_previews::"))
retouch = p("✍️gesture/👣️retouch-preview/🦀️.rs")
edit(retouch, "use super::held_previews::patch::{Patch,PatchBlend,PatchPixels};\nuse super::EditParams;\n", "use semio_framework_surface_paint_stroke::held_previews::patch::{Patch,PatchBlend,PatchPixels};\nuse semio_framework_surface_paint_stroke::EditParams;\n")

host = p("🖥️raster-host/🦀️.rs")
text = read(host)
line = next(row for row in text.split("\n") if "fn layer_pixel_buffer_key" in row)
write(host, text.replace(line + "\n\n", ""))

lib = p("🦀️.rs")
edit(lib, "pub use gesture::{EditParams,PaintEditCommand,PaintTarget,RASTER_STROKE_STREAM_BATCH};\n", "pub use gesture::RASTER_STROKE_STREAM_BATCH;\npub use semio_framework_surface_paint_stroke::{EditParams,PaintEditCommand,PaintTarget};\n")
edit(lib, '#[path = "🧩️compositing/🦀️.rs"]\nmod compositing;\n', "use semio_framework_surface_paint_compositing::{layer_pixel_buffer_key,RetainedComposite,View,FRAME_COMPOSITE_STEPS,SCENE_COMPOSITE_STEPS};\n")
edit(lib, '#[path = "📄️document-json/🦀️.rs"]\nmod document_json;\nuse document_json::*;\n\n#[path = "⚠️errors-and-pixels/🦀️.rs"]\nmod errors_and_pixels;\npub use errors_and_pixels::*;\n',
     'use semio_framework_surface_paint_document::*;\npub use semio_framework_surface_paint_document::FrameworkSurfacePaintError;\n\n#[path = "🏁️checkerboard/🦀️.rs"]\nmod checkerboard;\nuse checkerboard::*;\n')

sources = []
for folder, _, files in os.walk(PAINT):
    if "📦️packages" in folder:
        continue
    for name in files:
        if name.endswith(".rs"):
            sources.append(os.path.join(folder, name))
moved_roots = {p("🧩️compositing/🦀️.rs"), p("📄️document-json/🦀️.rs")}
for path in sources:
    if path in moved_roots:
        continue
    text = read(path)
    new = re.sub(r"(?:RasterHost|Self)::layer_pixel_buffer_key\(", "layer_pixel_buffer_key(", text)
    new = new.replace("compositing::RetainedComposite", "RetainedComposite").replace("compositing::View", "View")
    new = new.replace("compositing::SCENE_COMPOSITE_STEPS", "SCENE_COMPOSITE_STEPS").replace("compositing::FRAME_COMPOSITE_STEPS", "FRAME_COMPOSITE_STEPS")
    new = new.replace("super::super::gesture::held_previews::", "semio_framework_surface_paint_stroke::held_previews::").replace("super::super::gesture::resend::", "semio_framework_surface_paint_stroke::resend::")
    new = new.replace("gesture::RETOUCH_PATH_BYTES", "semio_framework_surface_paint_stroke::compaction::RETOUCH_PATH_BYTES")
    new = new.replace("pixel_tools::gradient_color(", "semio_framework_surface_paint_stroke::held_previews::patch::gradient_color(")
    for name in ["EditParams", "PaintEditCommand", "PaintTarget"]:
        new = new.replace("gesture::" + name, name)
    if new != text:
        write(path, new)
        print("callers:", path)

FRAMEWORK = "🧰️framework"


def package(directory, name, identifier, description, dependencies, dev=""):
    home = directory + "/📦️packages/🦀️rust"
    root = os.path.relpath(FRAMEWORK, home)
    body = f"""[package]
workspace = "{root}"
name = "{name}"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "{description}"

[package.metadata.semio]
role = "framework"
id = "{identifier}"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
"""
    for dependency, target, extra in dependencies:
        relative = os.path.relpath(FRAMEWORK + "/" + target + "/📦️packages/🦀️rust", home)
        body += f'{dependency} = {{ path = "{relative}"{extra} }}\n'
    body += dev
    write(home + "/Cargo.toml", body)
    short = name.replace("semio-framework-", "framework-")
    write(home + "/📋️project.json", json.dumps({"name": f"@semio-tech/{short}-rs", "tags": ["scope:framework", "language:rust"]}, indent=2) + "\n")
    return {"name": f"@semio-tech/{short}-rs", "root": home, "manifest": home + "/📋️project.json", "packages": []}


M = "🔨️modules/"
SP = M + "🗺️surface/🎨️paint"
canvas = ("canvas", M + "🖼️canvas", ', package = "semio-framework-canvas"')
pixels = ("semio-framework-pixels", M + "🔲️pixels", "")
style = ("semio-framework-pixels-layer-style", M + "🔲️pixels/💄️layer-style", "")
value = ("semio-framework-value", M + "🌱️value", "")
serde = 'serde = { version = "1.0.219", features = ["derive"] }\nserde_json = "1.0.140"\n'

owners = [
    package(p("📄️document-json"), "semio-framework-surface-paint-document", "surface-paint-document", "Surface paint: the document wire records, layer tree, compositor stack and parser",
            [canvas, pixels, style, ("semio-framework-pack-json", M + "🎒️pack/🔤️json", ""), value], serde),
    package(p("🧩️compositing"), "semio-framework-surface-paint-compositing", "surface-paint-compositing", "Surface paint: retained, budgeted document composites",
            [canvas, pixels, style, ("semio-framework-pixels-layer-style-render", M + "🔲️pixels/💄️layer-style/🖼️render", ""), value], 'serde_json = "1.0.140"\n'),
    package(p("✍️gesture/🧾️edit"), "semio-framework-surface-paint-stroke", "surface-paint-stroke", "Surface paint: the paint edit, its live tiles, held previews, resends and path compaction",
            [canvas, pixels, ("semio-framework-pixels-adjust", M + "🔲️pixels/🎛️adjust", ""), ("semio-framework-surface-paint-pixel-keys", SP + "/🎹️pixel-keys", "")],
            serde + '\n[dev-dependencies]\nimage = { version = "0.25", default-features = false, features = ["png"] }\n'),
]

manifest = p("📦️packages/🦀️rust/Cargo.toml")
edit(manifest, 'semio-framework-surface-paint-transform-gesture = { path = "../../🔄️transform-gesture/📦️packages/🦀️rust" }\n',
     'semio-framework-surface-paint-transform-gesture = { path = "../../🔄️transform-gesture/📦️packages/🦀️rust" }\n'
     'semio-framework-surface-paint-document = { path = "../../📄️document-json/📦️packages/🦀️rust" }\n'
     'semio-framework-surface-paint-compositing = { path = "../../🧩️compositing/📦️packages/🦀️rust" }\n'
     'semio-framework-surface-paint-stroke = { path = "../../✍️gesture/🧾️edit/📦️packages/🦀️rust" }\n')

members = FRAMEWORK + "/Cargo.toml"
anchor = '    "🔨️modules/🗺️surface/🎨️paint/🧲️snapping/📦️packages/🦀️rust",\n'
edit(members, anchor, anchor + "".join(f'    "{SP}/{name}/📦️packages/🦀️rust",\n' for name in ["📄️document-json", "🧩️compositing", "✍️gesture/🧾️edit"]))

build = "📋️build-owners.json"
text = read(build)
at = text.index('"name": "@semio-tech/framework-surface-paint-snapping-rs"')
at = text.rindex("{", 0, at)
indent = text[text.rindex("\n", 0, at) + 1:at]
rows = "".join(json.dumps(row, indent=2, ensure_ascii=False).replace("\n", "\n" + indent) + ",\n" + indent for row in owners)
write(build, text[:at] + rows + text[at:])
json.loads(read(build))
print("done")
