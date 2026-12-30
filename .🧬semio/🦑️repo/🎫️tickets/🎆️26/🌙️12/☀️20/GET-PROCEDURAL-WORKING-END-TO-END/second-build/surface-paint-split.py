"""🗂️ Splits `semio-framework-surface-paint`: moves its host-free modules into `semio-framework-surface-paint-layers`, rewires the facade, the manifests, the build owners and every Cargo.lock naming the facade. Usage: python3 -I surface-paint-split.py <tree>"""
import glob, os, re, stat, sys

tree = os.path.abspath(sys.argv[1])
paint = "🧰️framework/🔨️modules/🗺️surface/🎨️paint"
P = os.path.join(tree, paint)
L = os.path.join(P, "🗂️layers")
assert not os.path.exists(L), "already split"


def read(path):
    return open(path, encoding="utf-8", newline="").read()


def write(path, text):
    mode = stat.S_IMODE(os.stat(path).st_mode) if os.path.exists(path) else None
    if mode is not None:
        os.chmod(path, mode | stat.S_IWUSR)
    open(path, "w", encoding="utf-8", newline="").write(text)
    if mode is not None:
        os.chmod(path, mode)


def sub(path, old, new, count=1):
    text = read(path)
    found = text.count(old)
    assert found == count, (path, old, found)
    write(path, text.replace(old, new))


def writable(directory):
    mode = stat.S_IMODE(os.stat(directory).st_mode)
    if not mode & stat.S_IWUSR:
        os.chmod(directory, mode | stat.S_IWUSR)


def move(source, target):
    os.makedirs(os.path.dirname(target), exist_ok=True)
    writable(os.path.dirname(source))
    os.rename(source, target)


def cut(path, start, end):
    text = read(path)
    a = text.index(start)
    b = text.index(end, a) if end else len(text)
    write(path, text[:a] + text[b:])
    return text[a:b]


facade = os.path.join(P, "🦀️.rs")
gesture = os.path.join(P, "✍️gesture/🦀️.rs")
upload = os.path.join(P, "📥️image-upload/🦀️.rs")
pixel_tools = os.path.join(P, "🖌️pixel-tools/🦀️.rs")
tests = os.path.join(P, "🧪️tests/🔬️unit/🦀️.rs")
writable(P)

for name in ("⚠️errors-and-pixels", "📄️document-json", "🧩️compositing"):
    move(os.path.join(P, name), os.path.join(L, name))
for name in ("🖌️live-stroke", "📌️held-previews", "🪢️compaction", "📮️resend"):
    move(os.path.join(P, "✍️gesture", name), os.path.join(L, name))
for path in glob.glob(os.path.join(glob.escape(L), "**", "🦀️.rs"), recursive=True):
    if "🧪️tests" not in path:
        text = read(path)
        write(path, text.replace("pub(super)", "pub").replace("pub(crate)", "pub"))

sub(os.path.join(L, "🖌️live-stroke/🦀️.rs"), "use super::super::RasterImage;", "use super::RasterImage;")
errors = os.path.join(L, "⚠️errors-and-pixels/🦀️.rs")
helpers = cut(errors, "#[cfg(test)]\npub fn apply_brightness_contrast", "// #endregion 🔖️Pixels")
helpers = helpers.replace("#[cfg(test)]\npub fn apply_brightness_contrast", "/// 🔆️ Reference brightness and contrast of straight RGBA pixels.\nfn apply_brightness_contrast").replace("#[cfg(test)]\npub fn apply_blur_box", "/// 🌫️ Reference box blur of straight RGBA pixels.\nfn apply_blur_box")
sub(errors, "the checkerboard, image and test-only brightness and blur pixel helpers", "the checkerboard pixel helper")
sub(tests, "#[test]\nfn apply_brightness_contrast_shifts_brightness()", helpers + "#[test]\nfn apply_brightness_contrast_shifts_brightness()")

sub(os.path.join(L, "🧩️compositing/🦀️.rs"), "RasterHost::layer_pixel_buffer_key", "layer_pixel_buffer_key", 2)

patch = os.path.join(L, "📌️held-previews/🩹️patch/🦀️.rs")
text = read(pixel_tools)
at = text.index("pub(super) fn gradient_color")
start = at
while True:
    previous = text.rfind("\n", 0, start - 1) + 1
    if not text[previous:start].startswith("///"):
        break
    start = previous
depth, end = 0, text.index("{", at)
while True:
    depth += {"{": 1, "}": -1}.get(text[end], 0)
    end += 1
    if depth == 0:
        break
gradient = text[start:end].replace("pub(super) fn", "pub fn") + "\n"
write(pixel_tools, (text[:start] + text[end:].lstrip("\n")).rstrip("\n") + "\n")
sub(pixel_tools, "use super::*;\n", "use super::*;\npub(super) use semio_framework_surface_paint_layers::held_previews::patch::gradient_color;\n")
sub(patch, "super::super::super::pixel_tools::gradient_color(", "gradient_color(")
sub(patch, "impl Patch{", gradient + "\nimpl Patch{")

queue_body = cut(upload, "/// 🧵️ One queued decode", "impl RasterHost {")
sub(upload, "PngScanlineDecoder,PngScanlineStep,RasterImage as PixelImage}", "RasterImage as PixelImage}")
sub(upload, "use std::collections::VecDeque;\n", "pub(super) use semio_framework_surface_paint_layers::upload_queue::UploadQueue;\n")
sub(upload, "self.uploads.generation}", "self.uploads.generation()}")
sub(upload, "Budgeted PNG uploads of surface paint: a queue of resumable scanline decodes that a frame advances in slices instead of decoding on the host call.", "Budgeted PNG uploads of surface paint: the host operations over the upload queue, which a frame advances in slices instead of decoding on the host call.")
queue_body = queue_body.replace("pub(super)", "pub").replace("    pub fn cancel(&mut self)", "    /// 🔢️ Counts admissions, replacements and removals.\n    pub fn generation(&self)->u64{self.generation}\n    pub fn cancel(&mut self)")
os.makedirs(os.path.join(L, "📥️upload-queue"))
open(os.path.join(L, "📥️upload-queue/🦀️.rs"), "w", encoding="utf-8").write("//! 📥️ The queue of resumable PNG scanline decodes of surface paint. See [`super`].\n\nuse super::*;\nuse semio_framework_pixels::{editing::PixelProgress,PngScanlineDecoder,PngScanlineStep,RasterImage as PixelImage};\nuse std::collections::VecDeque;\n\n" + queue_body.rstrip("\n") + "\n")

target_enum = cut(gesture, "#[derive(Clone,Copy,Debug,PartialEq,Eq)]\npub enum PaintTarget", "pub(super) struct PaintGesture")
text = read(gesture)
at = text.index("impl PaintEditCommand {")
command_impl = text[at:]
write(gesture, text[:at].rstrip("\n") + "\n")
command = target_enum.replace("    target:PaintTarget,", "    pub target:PaintTarget,").rstrip("\n") + "\n\n" + command_impl
os.makedirs(os.path.join(L, "✏️paint-edit"))
open(os.path.join(L, "✏️paint-edit/🦀️.rs"), "w", encoding="utf-8").write("//! ✏️ The edit intent of surface paint that a gesture dispatches: the paint target, the parameters and the command. See [`super`].\n\n" + command)

retouch_bytes = cut(gesture, "/// ✉️ The bytes a retouch path may take", "impl PaintGesture {")
compaction = os.path.join(L, "🪢️compaction/🦀️.rs")
sub(compaction, "use super::RETOUCH_PATH_BYTES;\n", "")
sub(compaction, "/// 📐️ The farthest", retouch_bytes.replace("pub(super)", "pub") + "/// 📐️ The farthest")

text = read(gesture)
a = text.index('#[path = "🖌️live-stroke/🦀️.rs"]')
b = text.index("/// 🌊️ How many new samples")
write(gesture, text[:a] + '#[path = "👣️retouch-preview/🦀️.rs"]\npub(super) mod retouch_preview;\n#[path = "⏳️settling/🦀️.rs"]\npub(super) mod settling;\npub(super) use semio_framework_surface_paint_layers::{held_previews,live_stroke,resend};\npub(super) use semio_framework_surface_paint_layers::compaction::{self,RETOUCH_PATH_BYTES};\npub use semio_framework_surface_paint_layers::{EditParams,PaintEditCommand,PaintTarget};\n\n' + text[b:])

sub(os.path.join(P, "🖥️raster-host/🦀️.rs"), 'pub(super) fn layer_pixel_buffer_key(id: &str) -> String { format!("layer:{id}") }', "pub(super) fn layer_pixel_buffer_key(id: &str) -> String { layer_pixel_buffer_key(id) }")

sub(facade, '#[path = "🧩️compositing/🦀️.rs"]\nmod compositing;\n', "use semio_framework_surface_paint_layers::{compositing,layer_pixel_buffer_key};\n")
sub(facade, '#[path = "📄️document-json/🦀️.rs"]\nmod document_json;\nuse document_json::*;\n', "use semio_framework_surface_paint_layers::document_json::*;\n")
sub(facade, '#[path = "⚠️errors-and-pixels/🦀️.rs"]\nmod errors_and_pixels;\npub use errors_and_pixels::*;\n', "use semio_framework_surface_paint_layers::checkerboard_rgba;\npub use semio_framework_surface_paint_layers::FrameworkSurfacePaintError;\n")

open(os.path.join(L, "🦀️.rs"), "w", encoding="utf-8").write('''//! 🗂️ The layers of surface paint without the raster host: the document records and their parser, the retained composite, the
//! upload queue, and what a stroke keeps over the pictures: its edit intent, live tiles, held previews, patches, resends and
//! path compaction.

use canvas::{Affine,BlendMode,RasterImage};
use semio_framework_pixels::compositing::layers::{RasterStackContent,RasterStackLayer};
use semio_framework_surface_paint_pixel_keys::STROKE_POINT_CAP;
use serde::Deserialize;
use std::collections::HashMap;
use std::sync::Arc;

#[path = "⚠️errors-and-pixels/🦀️.rs"]
mod errors_and_pixels;
pub use errors_and_pixels::*;

#[path = "📄️document-json/🦀️.rs"]
pub mod document_json;
use document_json::*;

#[path = "🧩️compositing/🦀️.rs"]
pub mod compositing;

#[path = "📥️upload-queue/🦀️.rs"]
pub mod upload_queue;

#[path = "✏️paint-edit/🦀️.rs"]
mod paint_edit;
pub use paint_edit::{EditParams,PaintEditCommand,PaintTarget};

#[path = "🖌️live-stroke/🦀️.rs"]
pub mod live_stroke;

#[path = "📌️held-previews/🦀️.rs"]
pub mod held_previews;

#[path = "📮️resend/🦀️.rs"]
pub mod resend;

#[path = "🪢️compaction/🦀️.rs"]
pub mod compaction;

/// 🔑️ The image buffer key of a layer whose document names none.
pub fn layer_pixel_buffer_key(id: &str) -> String {
    format!("layer:{id}")
}
''')

sub(facade, "// 🌱️ `ToValue`/`FromValue` here is the first-party analog of `Serialize`/`Deserialize` below, for\n// ticket 26/09/01/RUNTIME-DEPENDENCY-ELIMINATION-FOR-S-PLUGINS-AND-ARTIFACTS.\nuse serde::Deserialize;\n", "")
sub(facade, "use semio_framework_surface_paint_layers::checkerboard_rgba;\n", "#[cfg(test)]\nuse semio_framework_surface_paint_layers::checkerboard_rgba;\n")
sub(gesture, "pub(super) use semio_framework_surface_paint_layers::compaction::{self,RETOUCH_PATH_BYTES};\n", "pub(super) use semio_framework_surface_paint_layers::compaction;\n#[cfg(test)]\npub(super) use semio_framework_surface_paint_layers::compaction::RETOUCH_PATH_BYTES;\n")
sub(os.path.join(L, "🦀️.rs"), "layers::{RasterStackContent,RasterStackLayer};", "layers::RasterStackLayer;")

rust = os.path.join(L, "📦️packages/🦀️rust")
os.makedirs(rust)
open(os.path.join(rust, "Cargo.toml"), "w", encoding="utf-8").write('''[package]
workspace = "../../../../../.."
name = "semio-framework-surface-paint-layers"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Surface paint: document records, retained composite, upload queue, edit intents and stroke previews without the raster host"

[package.metadata.semio]
role = "framework"
id = "surface-paint-layers"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
canvas = { path = "../../../../../🖼️canvas/📦️packages/🦀️rust", package = "semio-framework-canvas" }
semio-framework-value = { path = "../../../../../🌱️value/📦️packages/🦀️rust" }
serde = { version = "1.0.219", features = ["derive"] }
serde_json = "1.0.140"
semio-framework-pixels = { path = "../../../../../🔲️pixels/📦️packages/🦀️rust" }
semio-framework-pixels-adjust = { path = "../../../../../🔲️pixels/🎛️adjust/📦️packages/🦀️rust" }
semio-framework-surface-paint-pixel-keys = { path = "../../../🎹️pixel-keys/📦️packages/🦀️rust" }

[dev-dependencies]
image = { version = "0.25", default-features = false, features = ["png"] }
''')
open(os.path.join(rust, "📋️project.json"), "w", encoding="utf-8").write(read(os.path.join(P, "📦️packages/🦀️rust/📋️project.json")).replace("framework-surface-paint-rs", "framework-surface-paint-layers-rs"))

sub(os.path.join(P, "📦️packages/🦀️rust/Cargo.toml"), 'semio-framework-surface-paint-transform-gesture = {', 'semio-framework-surface-paint-layers = { path = "../../🗂️layers/📦️packages/🦀️rust" }\nsemio-framework-surface-paint-transform-gesture = {')
member = '    "🔨️modules/🗺️surface/🎨️paint/%s/📦️packages/🦀️rust",\n'
sub(os.path.join(tree, "🧰️framework/Cargo.toml"), member % "🎹️pixel-keys", member % "🎹️pixel-keys" + member % "🗂️layers")

owners = os.path.join(tree, "📋️build-owners.json")
text = read(owners)
at = text.rindex("    {", 0, text.index('"@semio-tech/framework-surface-paint-pixel-keys-rs"'))
base = paint + "/🗂️layers/📦️packages/🦀️rust"
write(owners, text[:at] + '    {\n      "name": "@semio-tech/framework-surface-paint-layers-rs",\n      "root": "%s",\n      "manifest": "%s/📋️project.json",\n      "packages": []\n    },\n' % (base, base) + text[at:])

sub(os.path.join(tree, "🧰️framework/🔨️modules/🌱️value/🎟️control/🧬️contract/📦️effect/🧪️tests/source-hazards.test.ts"), "🎨️paint/🧩️compositing/🦀️.rs", "🎨️paint/🗂️layers/🧩️compositing/🦀️.rs")

kept = ("semio-framework-canvas", "semio-framework-pixels", "semio-framework-pixels-adjust", "semio-framework-value", "serde", "serde_json")
for directory, names, files in os.walk(tree):
    names[:] = [n for n in names if n not in ("node_modules", ".git", ".cache", "target", "🗑️generated", ".🧬semio")]
    if "Cargo.lock" not in files:
        continue
    lock = os.path.join(directory, "Cargo.lock")
    blocks = read(lock).split("\n[[package]]\n")
    index = next((i for i, b in enumerate(blocks) if b.startswith('name = "semio-framework-surface-paint"\n')), None)
    if index is None:
        continue
    old = re.findall(r'^ "(.*)",$', blocks[index], re.M)
    wanted = [d for d in old if d.split()[0] in kept] + ["semio-framework-surface-paint-pixel-keys"]
    if any(d.split()[0] == "kurbo" for d in old):
        wanted += [d for d in old if d.split()[0] == "image"]
    order = lambda d: d.split()
    listed = sorted(old + ["semio-framework-surface-paint-layers"], key=order)
    blocks[index] = re.sub(r"dependencies = \[\n.*?\]", lambda _: "dependencies = [\n" + "".join(f' "{d}",\n' for d in listed) + "]", blocks[index], flags=re.S)
    new = 'name = "semio-framework-surface-paint-layers"\nversion = "0.1.0"\ndependencies = [\n' + "".join(f' "{d}",\n' for d in sorted(wanted, key=order)) + "]\n"
    name = lambda b: re.match(r'name = "(.*?)"', b).group(1)
    position = next(i for i in range(1, len(blocks)) if name(blocks[i]) > "semio-framework-surface-paint-layers")
    blocks.insert(position, new)
    write(lock, "\n[[package]]\n".join(blocks))
    print("lock", os.path.relpath(lock, tree), "dev" if "image" in " ".join(wanted) else "")
