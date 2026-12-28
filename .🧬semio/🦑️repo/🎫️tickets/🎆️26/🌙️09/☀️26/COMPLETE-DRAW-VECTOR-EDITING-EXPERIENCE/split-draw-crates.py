"""✂️ Splits the draw crates that phase B pushes over the source budget: only mounts and manifests move, every source file stays where it is.

Run: python3 -I -B split-draw-crates.py check|apply
It edits the tree as it is after the first picture and before the lists of phase B; `check` writes nothing. A second `apply` finds the new crates and changes nothing.
"""
import json, os, posixpath, re, sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), *[".."] * 7))
D = "✏️s/🔌️plugins/🖍️draw/🗿️artifacts/🖍️drawing"
SUBSETS = D + "/🏅️standards/🔖️1/🪆️subsets"
S = SUBSETS + "/✳️any"
E = S + "/✏️editor"
STYLE = SUBSETS + "/🎨️style"
FLOW = "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw"
MANIFEST = "📦️packages/🦀️rust/Cargo.toml"
P = "semio-s-artifact-draw-drawing-"
M = "semio_s_artifact_draw_drawing_"
changed, problems = {}, []


def read(rel):
    if rel in changed:
        return changed[rel]
    try:
        with open(os.path.join(ROOT, rel), encoding="utf-8", newline="") as handle:
            return handle.read()
    except (FileNotFoundError, NotADirectoryError):
        return None


def need(rel):
    found = read(rel)
    if found is None:
        problems.append("missing file: " + rel)
    return found or ""


def replace(rel, old, new, count=1):
    text = need(rel)
    found = text.count(old)
    if found != count:
        problems.append(f"{rel}: {old[:90]!r} found {found} times, expected {count}")
        return
    changed[rel] = text.replace(old, new)


def create(rel, text):
    if read(rel) is not None:
        problems.append("already there: " + rel)
    changed[rel] = text


def ident(name):
    return name.replace("-", "_")


def closure(start):
    """The sources a root file mounts, test mounts included."""
    seen, todo = {}, [start]
    while todo:
        rel = posixpath.normpath(todo.pop())
        if rel in seen or read(rel) is None:
            continue
        seen[rel] = read(rel)
        todo += [posixpath.join(posixpath.dirname(rel), path) for path in re.findall(r'#\[path\s*=\s*"([^"]+\.rs)"\]', seen[rel])]
    return seen


def sections(manifest):
    found, name = {}, None
    for line in manifest.split("\n"):
        if re.match(r"\[", line):
            name = line.strip()
            found[name] = []
        elif name and line.strip():
            found[name].append(line)
    return found


def relocate(line, source, target):
    return re.sub(r'(\bpath\s*=\s*)"([^"]+)"', lambda match: f'{match[1]}"{posixpath.relpath(posixpath.normpath(posixpath.join(source, match[2])), target)}"', line)


def dependency(line):
    found = re.match(r"([\w-]+)\s*=", line)
    return found[1] if found else None


def manifest(parent, folder, name, description, sources, extra=(), prune_all=False):
    """A library manifest like the parent's, keeping the draw crates (with `prune_all`: every crate) the sources name."""
    source_folder, target = posixpath.dirname(f"{parent}/{MANIFEST}"), posixpath.dirname(f"{folder}/{MANIFEST}")
    held = sections(need(f"{parent}/{MANIFEST}"))
    words = set(re.findall(r"\b\w+\b", "\n".join(sources.values())))
    kept = {}
    for section in ("[dependencies]", "[dev-dependencies]"):
        lines = []
        for line in held.get(section, []):
            key = dependency(line)
            if key is None:
                problems.append(f"{parent}: unread manifest line {line!r}")
            elif section == "[dev-dependencies]" or ident(key) in words or not (prune_all or key.startswith(P)):
                lines.append(relocate(line, source_folder, target))
        kept[section] = lines
    kept["[dependencies]"] += [line for line in extra if dependency(line) not in map(dependency, kept["[dependencies]"])]
    named = {dependency(line) for line in kept["[dependencies]"]}
    features = []
    for line in held.get("[features]", []):
        key, _, value = line.partition("=")
        entries = [entry for entry in re.findall(r'"([^"]+)"', value) if entry.split("/")[0].removeprefix("dep:") in named]
        features.append(f"{key.strip()} = [{', '.join(json.dumps(entry, ensure_ascii=False) for entry in entries)}]")
    package = []
    for line in held["[package]"]:
        key = line.partition("=")[0].strip()
        if key == "workspace":
            line = relocate(line.replace("workspace", "path", 1), source_folder, target).replace("path", "workspace", 1)
        elif key == "name":
            line = f'name = "{name}"'
        elif key == "description":
            line = f'description = "{description}"'
        package.append(line)
    lib = '[lib]\npath = "../../🦀️.rs"'
    blocks = ["\n".join(["[package]"] + package), '[package.metadata.semio]\nrole = "library"', "[lints]\nworkspace = true", lib]
    if features:
        blocks.append("\n".join(["[features]"] + features))
    blocks.append("\n".join(["[dependencies]"] + kept["[dependencies]"]))
    if kept["[dev-dependencies]"]:
        blocks.append("\n".join(["[dev-dependencies]"] + kept["[dev-dependencies]"]))
    create(f"{folder}/{MANIFEST}", "\n\n".join(blocks) + "\n")
    return named


def header(root):
    return "\n".join(line for line in need(root).split("\n") if re.match(r"#!\[|extern crate ", line))


def forward(parent, names, feature="testkit"):
    """The parent depends on the new crates and hands its `testkit` on to them."""
    rel = f"{parent}/{MANIFEST}"
    text = need(rel)
    lines = "".join(f"{name} = {{ workspace = true }}\n" for name in names)
    text = text.replace("[dependencies]\n", "[dependencies]\n" + lines, 1)
    found = re.search(rf"(?m)^{feature} = \[(.*)\]$", text)
    if found:
        entries = re.findall(r'"([^"]+)"', found[1]) + [f"{name}/{feature}" for name in names]
        text = text[:found.start()] + f"{feature} = [{', '.join(json.dumps(entry, ensure_ascii=False) for entry in entries)}]" + text[found.end():]
    changed[rel] = text


def register(parent_name, name, folder):
    """Workspace member, workspace dependency, build owner and native list entry of one new draw crate."""
    relative = posixpath.relpath(posixpath.dirname(f"{folder}/{MANIFEST}"), D)
    replace(f"{D}/Cargo.toml", "members = [\n", f'members = [\n    "{relative}",\n')
    replace(f"{D}/Cargo.toml", f"[workspace.dependencies.{parent_name}]\n", f'[workspace.dependencies.{name}]\npath = "{relative}"\n\n[workspace.dependencies.{parent_name}]\n')
    native = f"{D}/📦️packages/🦀️rust/📋️native/🔣️.json"
    text = need(native)
    entry = re.search(r'(?m)^([ \t]*)\{\s*"name": "' + re.escape(parent_name) + r'",[^{}]*\}', text)
    if not entry:
        problems.append(f"{native}: no entry of {parent_name}")
        return
    added = entry[0].replace(parent_name, name)
    added = re.sub(r'("manifest": )"[^"]*"', lambda match: f'{match[1]}"{relative}/Cargo.toml"', added)
    changed[native] = text[:entry.start()] + added + ",\n" + text[entry.start():]


def owner(name, folder, before):
    rel = "📋️build-owners.json"
    text = need(rel)
    entry = re.search(r'(?m)^([ \t]*)\{\n[ \t]*"name": "' + re.escape(before) + r'",\n', text)
    if not entry:
        problems.append(f"{rel}: no entry of {before}")
        return
    indent, root = entry[1], posixpath.dirname(f"{folder}/{MANIFEST}")
    block = f'{indent}{{\n{indent}  "name": "{name}",\n{indent}  "root": "{root}",\n{indent}  "manifest": "{root}/Cargo.toml",\n{indent}  "packages": []\n{indent}}},\n'
    changed[rel] = text[:entry.start()] + block + text[entry.start():]


def locks(candidates, parent_name, name, named):
    """Adds the new package to every lock that holds the parent, with the parent's locked dependencies it also has."""
    for rel in candidates:
        text = read(rel)
        if text is None:
            continue
        head, *blocks = text.rstrip("\n").split("\n[[package]]\n")
        blocks = [block.rstrip("\n") for block in blocks]
        at = next((at for at, block in enumerate(blocks) if block.startswith(f'name = "{parent_name}"\n')), None)
        if at is None:
            continue
        version = re.search(r'(?m)^version = "[^"]+"$', blocks[at])[0]
        listed = re.findall(r'(?m)^ "([^"]+)",$', blocks[at])
        packages = named["packages"]
        held = [entry for entry in listed if entry.split(" ")[0] in packages]
        held = sorted(set(held + named["internal"]))
        block = f'name = "{name}"\n{version}' + ("\ndependencies = [\n" + "".join(f' "{entry}",\n' for entry in held) + "]" if held else "")
        parent = sorted(set(listed + [name]))
        blocks[at] = re.sub(r"(?s)dependencies = \[\n.*?\]", lambda _: "dependencies = [\n" + "".join(f' "{entry}",\n' for entry in parent) + "]", blocks[at])
        blocks.append(block)
        blocks.sort(key=lambda block: re.match(r'name = "([^"]+)"', block)[1])
        changed[rel] = head + "".join("\n[[package]]\n" + block + "\n" for block in blocks)


DRAW_LOCKS = ["✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock", "✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock", "✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock", D + "/Cargo.lock", "✏️s/🔌️plugins/🖍️draw/🏭️bridge/Cargo.lock", "🌎️hub/Cargo.lock"]
FLOW_LOCKS = ["✏️s/🧑‍💻dev/🧩️composition/Cargo.lock", "✏️s/🧑‍💻dev/🌊️flow/Cargo.lock", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep/Cargo.lock", FLOW + "/Cargo.lock", "✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural/Cargo.lock", "✏️s/🔌️plugins/🌀️procedural/🗿️artifacts/🌀️generation2d/Cargo.lock"]


def crate(parent, folder, name, description, body, extra=(), prelude="", locking=None):
    """One new draw crate: its root file, manifest and every registration."""
    root = f"{folder}/🦀️.rs"
    parent_root = f"{parent}/🦀️.rs"
    create(root, f"//! {description}\n\n{header(parent_root)}\n{prelude}\n{body}")
    sources = closure(root)
    named = manifest(parent, folder, name, description.split(" ", 1)[1], sources, extra)
    parent_name = re.search(r'(?m)^name = "([^"]+)"', need(f"{parent}/{MANIFEST}"))[1]
    register(parent_name, name, folder)
    owner(name, folder, parent_name)
    internal = [dependency(line) for line in extra]
    locks(locking or DRAW_LOCKS, parent_name, name, {"packages": named, "internal": internal})
    return parent_name


def cut(rel, module):
    """Takes one `#[path] pub mod` mount, or one inline leaf block, out of a root file and answers it."""
    text = need(rel)
    found = re.search(rf'(?m)^#\[path = "\."\]\npub mod {module} \{{\n(?:    .*\n)*?\}}\n', text) or re.search(rf'(?m)^#\[path = "[^"]+"\]\npub mod {module};\n', text)
    if not found:
        problems.append(f"{rel}: no mount of {module}")
        return ""
    changed[rel] = text[:found.start()] + text[found.end():]
    return found[0]


def nested(block, prefix):
    return re.sub(r'#\[path = "(?!\.")([^"]+)"\]', lambda match: f'#[path = "{posixpath.normpath(prefix + match[1])}"]', block)


def style():
    root = f"{STYLE}/🦀️.rs"
    groups = {
        "style-paint": ("🖌️paint", "🖌️ Drawing paint mutation leaves: the fill, stroke and fill rule of a layer.", ["replace_layer_fill", "replace_layer_stroke", "set_layer_fill_rule"]),
        "style-compositing": ("✨️compositing", "✨️ Drawing compositing mutation leaves: the compositing, blend mode, opacity and group isolation of a layer.", ["replace_layer_compositing", "set_layer_blend_mode", "set_layer_opacity", "set_group_isolation"]),
    }
    names, uses = [], ""
    for short, (folder, description, modules) in groups.items():
        name = P + short
        body = "//#region 🪢️TaxonomyMounts\n" + "".join(nested(cut(root, module), "../") for module in modules) + "//#endregion 🪢️TaxonomyMounts\n"
        crate(STYLE, f"{STYLE}/{folder}", name, description, body, extra=["semio-framework-value-persistent = { workspace = true }"])
        names.append(name)
        uses += f"pub use {ident(name)}::{{{', '.join(modules)}}};\n"
    replace(root, "//#region 🪢️TaxonomyMounts\n", uses + "\n//#region 🪢️TaxonomyMounts\n")
    forward(STYLE, names)


def module_crate(parent, folder, name, description, modules, prefix, extra=()):
    """Moves whole modules of `parent` into a new crate that the parent re-exports."""
    root = f"{parent}/🦀️.rs"
    body = "".join(nested(cut(root, module), prefix) for module in modules)
    crate(parent, folder, name, description, body, extra)
    return name


def commands():
    parent = f"{E}/🎮️commands"
    name = P + "editor-import-commands"
    module_crate(parent, f"{E}/📥️import-commands", name, "📥️ Drawing editor import commands: the typed requests that bring images and documents into a drawing.", ["import_image", "import_document"], "../🎮️commands/")
    replace(f"{parent}/🦀️.rs", '#[path = "➕️add-layer/🦀️.rs"]\n', f'pub use {ident(name)}::{{import_image, import_document}};\n#[path = "➕️add-layer/🦀️.rs"]\n')
    forward(parent, [name])


def selection():
    parent = f"{E}/🎮️commands/🪜️commands-2"
    name = P + "editor-selection-commands"
    module_crate(parent, f"{E}/🎛️selection-commands", name, "🎛️ Drawing editor selection commands: the selection verbs with their paths, panel and ungroup, and the layer move they plan with.", ["edit_selection", "move_layer"], "../🎮️commands/🪜️commands-2/", ["semio-framework-value-persistent = { workspace = true }"])
    replace(f"{parent}/🦀️.rs", '#[path = "../✒️outline-stroke/🦀️.rs"]\n', f'pub use {ident(name)}::{{edit_selection, move_layer}};\n#[path = "../✒️outline-stroke/🦀️.rs"]\n')
    forward(parent, [name])


def work():
    """The paged storage step both writer crates share becomes public in the codec crate below them."""
    step = f"{S}/🚪️io/📤️export/🧵️serializers/🎟️work/🦀️.rs"
    replace(step, "use semio_s_artifact_draw_drawing_io::byte_writer::reserve;", "use crate::byte_writer::reserve;")
    changed[step] = need(step).replace("pub(crate) ", "pub ")
    replace(f"{S}/🚪️io/🦀️.rs", '#[path="🧵️write/🦀️.rs"]\npub mod byte_writer;\n', '#[path="🧵️write/🦀️.rs"]\npub mod byte_writer;\n\n#[path="📤️export/🧵️serializers/🎟️work/🦀️.rs"]\npub mod writer_work;\n')
    replace(f"{S}/🚪️io/📤️export/🦀️.rs", '#[path = "🧵️serializers/🎟️work/🦀️.rs"]\nmod writer_work;', f"use {M}io::writer_work;")


def writer():
    parent = f"{S}/🚪️io/📤️export"
    name = P + "write-pdf"
    adapter = f"{parent}/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🦀️.rs"
    body = '#[path = "../📤️export/🧵️serializers/🗿️artifacts/📖️pdf/🔖️1.4/✳️any/🧵️write/🦀️.rs"]\npub mod write;\n'
    prelude = f"#[cfg(test)]\nuse {M}model::snapshot::DrawingSnapshot;\nuse {M}io::writer_work;\n"
    crate(parent, f"{S}/🚪️io/📖️write-pdf", name, "📖️ Drawing PDF writer: the retained job that writes a scene plan as PDF 1.4.", body, prelude=prelude)
    replace(adapter, '#[path="🧵️write/🦀️.rs"]\npub mod write;', f"pub use {ident(name)}::write;")
    forward(parent, [name])


def reader():
    parent = f"{S}/🚪️io/📥️import"
    name = P + "read-svg"
    path = "../📥️import/🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"
    body = ('#[path = "."]\npub mod deserializers {\n    #[path = "."]\n    pub mod artifacts {\n        #[path = "."]\n        pub mod svg {\n            #[path = "."]\n            pub mod v1_1 {\n'
            f'                #[path = "{path}"]\n                pub mod any;\n            }}\n        }}\n    }}\n}}\n')
    crate(parent, f"{S}/🚪️io/🎨️read-svg", name, "🎨️ Drawing SVG reader: the deserializer that reads an SVG document into a drawing.", body, extra=["semio-ui-locale = { workspace = true }"])
    replace(f"{parent}/🦀️.rs", '#[path = "🧩️deserializers/🗿️artifacts/🎨️svg/🔖️1.1/✳️any/🦀️.rs"]\n                pub mod any;', f"pub use {ident(name)}::deserializers::artifacts::svg::v1_1::any;")
    forward(parent, [name])


def clipboard():
    parent = f"{E}/🕹️interaction"
    name = P + "editor-clipboard-packet"
    constant = re.search(r'(?m)^(?:///.*\n)?pub const DRAWING_PLAY_CONTROLLER_ID: &str = "[^"]+";\n', need(f"{parent}/🦀️.rs"))
    if not constant:
        problems.append("interaction: no DRAWING_PLAY_CONTROLLER_ID")
        return
    body = constant[0] + '\n#[path = "../📋️clipboard/🦀️.rs"]\npub mod clipboard;\n'
    crate(parent, f"{E}/📋️clipboard-packet", name, "📋️ Drawing clipboard packet: the typed selection fragment with its encoding and decoding.", body)
    replace(f"{parent}/🦀️.rs", constant[0], f"pub use {ident(name)}::DRAWING_PLAY_CONTROLLER_ID;\n")
    replace(f"{parent}/🦀️.rs", '#[path = "../📋️clipboard/🦀️.rs"]\npub mod clipboard;', f"pub use {ident(name)}::clipboard;")
    forward(parent, [name])


def flow():
    parent, folder, name = f"{FLOW}/📦️packages/🦀️rust", f"{FLOW}/📡️text", "semio-s-plugin-flow-draw-text"
    if read(f"{folder}/{MANIFEST}") is not None and "mod text_scene_wire;" not in need(f"{FLOW}/🦀️.rs"):
        return
    description = "Flow draw text wire: the retained text reply, request and cancellation the extension owns."
    sources = closure(f"{folder}/🦀️.rs")
    target = f"{folder}/📦️packages/🦀️rust"
    held = sections(need(f"{parent}/Cargo.toml"))
    words = set(re.findall(r"\b\w+\b", "\n".join(sources.values())))
    wanted = [relocate(line, parent, target) for line in held["[dependencies]"] if ident(dependency(line)) in words]
    tests = [relocate(line, parent, target) for line in held["[dev-dependencies]"]]
    package = []
    for line in held["[package]"]:
        key = line.partition("=")[0].strip()
        line = {"workspace": 'workspace = "../../.."', "name": f'name = "{name}"', "description": f'description = "{description}"'}.get(key, line)
        package.append(line)
    create(f"{target}/Cargo.toml", "\n\n".join(["\n".join(["[package]"] + package), "[lints]\nworkspace = true", '[package.metadata.semio]\nrole = "library"', '[lib]\npath = "../../🦀️.rs"',
                                                "\n".join(["[dependencies]"] + wanted), "\n".join(["[dev-dependencies]"] + tests)]) + "\n")
    replace(f"{FLOW}/Cargo.toml", '    "📦️packages/🦀️rust",\n', '    "📦️packages/🦀️rust",\n    "📡️text/📦️packages/🦀️rust",\n')
    replace(f"{parent}/Cargo.toml", "[dependencies]\n", f'[dependencies]\n{name} = {{ path = "{posixpath.relpath(target, parent)}" }}\n')
    replace(f"{FLOW}/🦀️.rs", '#[path = "📡️text/🦀️.rs"]\nmod text_scene_wire;', f"use {ident(name)} as text_scene_wire;")
    owner(name, folder, "semio-s-plugin-flow-draw-component")
    packages = {(re.search(r'package\s*=\s*"([^"]+)"', line) or [None, dependency(line)])[1] for line in wanted}
    locks(FLOW_LOCKS, "semio-s-plugin-flow-draw", name, {"packages": packages, "internal": []})


def main(argv):
    mode = argv[0] if argv else "check"
    if mode not in ("check", "apply"):
        sys.exit("usage: split-draw-crates.py check|apply")
    if read(f"{E}/📋️clipboard-packet/{MANIFEST}") is not None:
        print(f"{mode}: already applied")
        return
    for step in (style, commands, selection, work, writer, reader, clipboard, flow):
        step()
    if problems:
        print("\n".join(problems))
        sys.exit(1)
    if mode == "apply":
        for rel in sorted(changed):
            path = os.path.join(ROOT, rel)
            os.makedirs(os.path.dirname(path), exist_ok=True)
            with open(path, "w", encoding="utf-8", newline="") as handle:
                handle.write(changed[rel])
    print(f"{mode}: {len(changed)} files {'written' if mode == 'apply' else 'would change'}")


main(sys.argv[1:])
