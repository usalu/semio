"""🧪️ Moves surface paint's tests to the crates of their subjects and to a companion test crate, after split-surface-paint.
usage: python3 split-surface-paint-tests-2026-12-24.py <clone root>; tests that read RasterHost internals stay."""
import json, os, re, sys

os.chdir(sys.argv[1])
FRAMEWORK = "🧰️framework"
SP = "🔨️modules/🗺️surface/🎨️paint"
PAINT = FRAMEWORK + "/" + SP
os.chdir(PAINT)


def read(path):
    with open(path, encoding="utf-8") as handle:
        return handle.read()


def write(path, text):
    os.makedirs(os.path.dirname(path) or ".", exist_ok=True)
    with open(path, "w", encoding="utf-8") as handle:
        handle.write(text)


ITEM = re.compile(r"^(?:pub(?:\([a-z]+\))? )?(fn|struct|enum|impl|const|static|mod|use|type|trait)\b\s*([A-Za-z_0-9]*)")


def items(text):
    lines = text.split("\n")
    starts = []
    for at, line in enumerate(lines):
        match = ITEM.match(line)
        if match:
            first = at
            while first > 0 and lines[first - 1].startswith(("#[", "///", "// #region", "// #endregion")):
                first -= 1
            starts.append((first, match.group(1), match.group(2)))
    out = []
    for index, (first, kind, name) in enumerate(starts):
        end = starts[index + 1][0] if index + 1 < len(starts) else len(lines)
        body = "\n".join(line for line in lines[first:end] if not line.startswith(("// #region", "// #endregion"))).rstrip()
        out.append({"kind": kind, "name": name, "body": body, "test": "#[test]" in body})
    head = "\n".join(lines[: starts[0][0]])
    return head, out


def strip(body):
    body = re.sub(r'r#".*?"#', '""', body, flags=re.S)
    body = re.sub(r'"(?:\\.|[^"\\])*"', '""', body)
    return re.sub(r"//[^\n]*", "", body)


host = read("🖥️raster-host/🦀️.rs")
fields = set(re.findall(r"^\s*pub\(super\) ([a-z_]+):", re.search(r"^pub struct RasterHost [^\n]*\{(.*?)^\}", host, re.M | re.S).group(1), re.M))
CALLS = ["checkerboard_rgba", "apply_brightness_contrast", "apply_blur_box", "dashed_rect_path", "picture_of", "advance_held", "content_cancel"]
TYPES = ["ScreenRect", "PickTargetJson", "CameraJsonIn"]


def internal(body):
    body = strip(body)
    return any(re.search(r"\b" + name + r"\s*\(", body) for name in CALLS) or any(re.search(r"\b" + name + r"\b", body) for name in TYPES) or any(
        re.search(r"\." + name + r"\b(?!\s*\()", body) for name in fields)


def closure(body, helpers):
    used, todo = set(), [body]
    while todo:
        text = strip(todo.pop())
        for name, helper in helpers.items():
            if name not in used and re.search(r"\b" + name + r"\b", text):
                used.add(name)
                todo.append(helper["body"])
    return used


def rebase(body, source, target):
    def moved(match):
        full = os.path.normpath(os.path.join(os.path.dirname(source), match.group(1)))
        relative = os.path.relpath(full, os.path.dirname(target))
        assert os.path.exists(os.path.join(os.path.dirname(target) if os.path.isdir(os.path.dirname(target)) else ".", relative)) or os.path.exists(full), full
        return f'include_str!("{relative}")'
    return re.sub(r'include_str!\("([^"]+)"\)', moved, body)


UNIT = "🧪️tests/🔬️unit/🦀️.rs"
HELD = "🧪️tests/🔬️unit/📌️held-previews/🦀️.rs"
DOCUMENT = "📄️document-json/🧪️tests/🦀️.rs"
STROKE = "✍️gesture/🧾️edit/🧪️tests/🦀️.rs"
PUBLIC = "🧪️tests/🌐️public/🦀️.rs"
SUPPORT = "🧪️tests/🧰️support/🦀️.rs"

head, unit = items(read(UNIT))
helpers = {item["name"]: item for item in unit if not item["test"] and item["kind"] not in ("use", "mod")}
tests = [item for item in unit if item["test"]]


def home(item):
    name = item["name"]
    if name.startswith(("parse_", "blend_from_str")):
        return "document"
    if name in ("a_long_retouch_path_keeps_every_sample", "pixel_tool_gradient_stops_interpolate_linearly"):
        return "stroke"
    reached = [item["body"]] + [helpers[helper]["body"] for helper in closure(item["body"], helpers)]
    return "stay" if any(internal(body) for body in reached) else "public"


placed = {item["name"]: home(item) for item in tests}
needs = {where: set() for where in ("document", "stroke", "public", "stay")}
for item in tests:
    needs[placed[item["name"]]] |= closure(item["body"], helpers)
shared = needs["public"] & needs["stay"]
grown = set(shared)
for name in shared:
    grown |= closure(helpers[name]["body"], helpers)
shared = grown

held_head, held = items(read(HELD))
held_helpers = {item["name"]: item for item in held if not item["test"] and item["kind"] not in ("use", "mod", "impl")}
LEDGER = ("the_ledger_ends_the_previews_the_shared_fixtures_name", "patches_lay_the_views_of_the_shared_fixture")
ledger_tests = [item for item in held if item["name"] in LEDGER]
assert len(ledger_tests) == 2
ledger_needs = set().union(*(closure(item["body"], held_helpers) for item in ledger_tests))
held_rest = [item for item in held if item["name"] not in LEDGER and item["kind"] != "use"]
rest_text = strip("\n".join(item["body"] for item in held_rest))
ledger_only = {name for name in ledger_needs if not re.search(r"\b" + name + r"\b", rest_text.replace("fn " + name, ""))}


def gather(where, source, target):
    out = []
    for item in unit:
        if item["test"] and placed[item["name"]] == where:
            out.append(rebase(item["body"], source, target))
        elif not item["test"] and item["name"] in needs[where] and (where in ("document", "stroke") or item["name"] not in shared):
            out.append(rebase(item["body"], source, target))
    return out


document = gather("document", UNIT, DOCUMENT)
write(DOCUMENT, "//! 📄️ The document parser against its wire records and the shared play fixtures.\nuse super::*;\n\n" + "\n\n".join(document) + "\n")

stroke = gather("stroke", UNIT, STROKE) + [rebase(item["body"], HELD, STROKE) for item in held if item["name"] in ledger_needs or item["name"] in LEDGER]
stroke = "\n\n".join(stroke).replace("semio_framework_surface_paint_stroke::held_previews::patch::gradient_color(", "gradient_color(").replace(
    "semio_framework_surface_paint_stroke::compaction::RETOUCH_PATH_BYTES", "RETOUCH_PATH_BYTES").replace("super::super::gesture::", "super::").replace("gesture::RETOUCH_PATH_BYTES", "RETOUCH_PATH_BYTES")
stroke = stroke.replace("super::super::PaintTarget", "PaintTarget")
imports = "use super::*;\nuse super::held_previews::{patch::{gradient_color,Patch,PatchBlend,PatchPixels},published_presses,HeldPreviews,LayerPicture};\n"
if "RETOUCH_PATH_BYTES" in stroke:
    imports += "use super::compaction::RETOUCH_PATH_BYTES;\n"
if "encode_path" in stroke:
    imports += "use semio_framework_pixels_adjust::encode_path;\n"
write(STROKE, "//! 🧾️ The held preview ledger, its patches, the gradient and the retouch path pages on the shared fixtures.\n" + imports + "use serde_json::{json,Value};\n\n" + stroke + "\n")

support = [rebase(helpers[item["name"]]["body"], UNIT, SUPPORT) for item in unit if item["name"] in shared and not item["test"]]
support = [re.sub(r"^((?:#\[[^\n]*\]\n|///[^\n]*\n)*)(fn|struct|const) ", r"\1pub(super) \2 ", body) for body in support]
if support:
    write(SUPPORT, "//! 🧰️ Helpers the host's own tests and its public-interface tests share.\nuse super::*;\n\n" + "\n\n".join(support) + "\n")

public = "\n\n".join(gather("public", UNIT, PUBLIC))
write(PUBLIC, "//! 🌐️ Surface paint through its public interface.\nuse super::*;\n\n" + public + "\n")

stay = [item["body"] for item in unit if item["kind"] not in ("use", "mod") and ((item["test"] and placed[item["name"]] == "stay") or (not item["test"] and item["name"] in needs["stay"] and item["name"] not in shared))]
mounts = "".join("\n\n" + item["body"] for item in unit if item["kind"] == "mod")
shared_mount = '#[path = "../🧰️support/🦀️.rs"]\nmod support;\nuse support::*;\n' if support else ""
write(UNIT, head.rstrip() + ("\n" if head.strip() else "") + "use super::*;\n" + shared_mount + "\n" + "\n\n".join(stay) + mounts + "\n")

kept = [item["body"] for item in held if item["name"] not in LEDGER and item["name"] not in ledger_only]
text = held_head.rstrip() + "\n" + "\n".join(item["body"] for item in held if item["kind"] == "use") + "\n\n" + "\n\n".join(item["body"] for item in held if item["kind"] != "use" and item["body"] in kept) + "\n"
write(HELD, text)


def mount(path, target):
    text = read(path).rstrip()
    write(path, text + f'\n\n#[cfg(test)]\n#[path = "{target}"]\nmod tests;\n')


mount("📄️document-json/🦀️.rs", "🧪️tests/🦀️.rs")
mount("✍️gesture/🧾️edit/🦀️.rs", "🧪️tests/🦀️.rs")

ROOT = "🧪️tests/🥣️companion/🦀️.rs"
everything = strip(public + "\n".join(support))
std = [name for name in ("BTreeMap", "HashMap", "HashSet") if re.search(r"\b" + name + r"\b", everything)]
root = "//! 🥣️ Companion laws of surface paint through its public interface. The test files stay at their taxonomy nodes and are mounted here.\n\n#![cfg(test)]\n\nuse semio_framework_surface_paint::*;\n"
if std:
    root += "use std::collections::{" + ",".join(std) + "};\n"
if support:
    root += '\n#[path = "../🧰️support/🦀️.rs"]\nmod support;\nuse support::*;\n'
root += '#[path = "../🌐️public/🦀️.rs"]\nmod host;\n'
write(ROOT, root)

directory = "🧪️tests/🥣️companion/📦️packages/🦀️rust"
framework = os.path.relpath("../../..", directory) if False else os.path.relpath(".", directory) + "/../../.."
relative = lambda target: os.path.relpath(target, directory)
dependencies = [("semio-framework-surface-paint", relative("📦️packages/🦀️rust")), ("semio-framework-pixels", os.path.normpath(relative(".") + "/../../🔲️pixels/📦️packages/🦀️rust")),
                ("semio-framework-pixels-adjust", os.path.normpath(relative(".") + "/../../🔲️pixels/🎛️adjust/📦️packages/🦀️rust"))]
manifest = f"""[package]
workspace = "{os.path.normpath(relative('.') + '/../../..')}"
name = "semio-framework-surface-paint-tests"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Companion laws of surface paint through its public interface"

[package.metadata.semio]
role = "framework"
id = "surface-paint-tests"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 262144
maxSourceFiles = 32
maxActiveLines = 4000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dev-dependencies]
"""
manifest += "".join(f'{name} = {{ path = "{path}" }}\n' for name, path in dependencies)
manifest += 'image = { version = "0.25", default-features = false, features = ["png"] }\nkurbo = "0.13.1"\nserde_json = "1.0.140"\n'
write(directory + "/Cargo.toml", manifest)
write(directory + "/📋️project.json", json.dumps({"name": "@semio-tech/framework-surface-paint-tests-rs", "tags": ["scope:framework", "language:rust"]}, indent=2) + "\n")

os.chdir(os.path.join("..", "..", "..", ".."))
members = FRAMEWORK + "/Cargo.toml"
text = read(members)
anchor = f'    "{SP}/🧲️snapping/📦️packages/🦀️rust",\n'
assert text.count(anchor) == 1
write(members, text.replace(anchor, anchor + f'    "{SP}/🧪️tests/🥣️companion/📦️packages/🦀️rust",\n'))
build = "📋️build-owners.json"
text = read(build)
at = text.rindex("{", 0, text.index('"name": "@semio-tech/framework-surface-paint-snapping-rs"'))
indent = text[text.rindex("\n", 0, at) + 1:at]
home_path = PAINT + "/" + directory
row = {"name": "@semio-tech/framework-surface-paint-tests-rs", "root": home_path, "manifest": home_path + "/📋️project.json", "packages": []}
text = text[:at] + json.dumps(row, indent=2, ensure_ascii=False).replace("\n", "\n" + indent) + ",\n" + indent + text[at:]
json.loads(text)
write(build, text)
from collections import Counter
print(Counter(placed.values()), "shared helpers:", sorted(shared))
