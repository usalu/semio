#!/usr/bin/env python3
"""🧬️ Makes or refreshes the playground copy outside the sync with APFS clones: the consistent framework of ~/.rb/rm, the last compiled remodel state (~/.rb/good), the live stdio sources and the live framework scripts, the rest of the live tree. Usage (repo root): python3 <this file> [destination]"""
import ctypes, json, os, shutil, sys

live = os.getcwd()
args = sys.argv[1:]
copy = os.path.abspath(args[0] if args else os.path.expanduser("~/.rb/pg"))
base = os.path.expanduser("~/.rb/rm")
based = ("🧰️framework", "✏️s", "🌎️hub", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml", "📋️build-owners.json", "📋️project.json", "📜️script.ts")
owned = ("✏️s/🔌️plugins/📸️remodel", "✏️s/🔌️plugins/🗄️stdio")
current = ("🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/📥️natural-file/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/♻️retirement/🦀️.rs", "🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/📜️declaration/🧩️app/🗂️natural-file-and-media-artifacts/🦀️.rs")
filled = ("✏️s/🔌️plugins/🏙️bim", "🧰️framework")
elements = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/"
standins = {
    elements + "🕸️NodeGraph/🪢️wire-drop/🟦️.ts": "🐍️standin-wire-drop.ts",
    elements + "🏛️ShellHost/⌨️gesture-keys/🟦️.ts": "🐍️standin-gesture-keys.ts",
    elements + "🏛️ShellHost/⚡️host-effects/🪟️open-window-effect/🟦️.ts": "🐍️standin-open-window-effect.ts",
    elements + "🛠️ShellHelpers/🪟️window-panes/📝️staged-args/🗂️picks/🟦️.ts": "🐍️standin-argument-picks.ts",
    elements + "🌐️World3dHost/🔍️view-fit/🎥️flight.tsx": "🐍️standin-view-fit-flight.tsx",
}
dependencies = os.path.join(live, ".cache/b/d/m/j")
used = set()
skipped_top = {".git", ".cache", ".nx", ".venv", ".claude", "node_modules", "🗑️generated", ".🧬semio", ".attempts", ".boot-recovery-guards"}
manifest_path = os.path.join(copy, ".playground-copy.json")
libc = ctypes.CDLL(None, use_errno=True)
manifest = {}
if os.path.exists(manifest_path):
    with open(manifest_path) as handle:
        manifest = json.load(handle)
counts = {"cloned": 0, "linked": 0, "kept": 0, "vanished": 0}


def relink(target):
    """🔗️ Moves an absolute link target into the copy."""
    if target.startswith(dependencies + os.sep):
        used.add(target[len(dependencies) + 1:].split(os.sep)[0])
    for origin, moved in ((dependencies, os.path.join(copy, ".deps")), (live, copy)):
        if target == origin or target.startswith(origin + os.sep):
            return moved + target[len(origin):]
    return target


def place(source, destination, key):
    """📄️ Clones one file or link when the live one changed since it was last taken."""
    try:
        state = os.lstat(source)
        stamp = [state.st_mtime_ns, state.st_size]
        if manifest.get(key) == stamp and os.path.lexists(destination):
            counts["kept"] += 1
            return
        if os.path.lexists(destination):
            os.remove(destination)
        if os.path.islink(source):
            os.symlink(relink(os.readlink(source)), destination)
            counts["linked"] += 1
        else:
            if libc.clonefile(os.fsencode(source), os.fsencode(destination), 0) != 0:
                shutil.copy2(source, destination)
            counts["cloned"] += 1
        manifest[key] = stamp
    except FileNotFoundError:
        counts["vanished"] += 1


def walk(source, destination, key, top=False, whole=False, left=()):
    """🚶️ Mirrors one directory, leaving out build output and the paths another layer owns."""
    os.makedirs(destination, exist_ok=True)
    os.chmod(destination, 0o755)
    try:
        entries = list(os.scandir(source))
    except FileNotFoundError:
        return
    for entry in entries:
        name = entry.name
        child = f"{key}/{name}" if key else name
        if (top and name in skipped_top) or name == "🗑️generated" or child in left:
            continue
        target = os.path.join(destination, name)
        if entry.is_dir(follow_symlinks=False):
            if name == "target" and any(os.path.exists(os.path.join(entry.path, mark)) for mark in ("CACHEDIR.TAG", ".rustc_info.json")):
                continue
            if name == "node_modules" and not top and not whole:
                continue
            walk(entry.path, target, child, whole=whole, left=left)
        else:
            place(entry.path, target, child)


def prune(prefix):
    """🧹️ Removes files of a live-owned subtree that the live tree no longer has."""
    for directory, names, files in os.walk(os.path.join(copy, prefix)):
        names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated")]
        for name in files:
            relative = os.path.relpath(os.path.join(directory, name), copy)
            if relative in manifest and not os.path.lexists(os.path.join(live, relative)):
                os.remove(os.path.join(copy, relative))
                del manifest[relative]


if True:
    walk(live, copy, "", top=True, left=based)
    for name in based:
        source = os.path.join(base, name)
        if os.path.isdir(source):
            walk(source, os.path.join(copy, name), name, left=owned)
        else:
            place(source, os.path.join(copy, name), name)
    held = {}
    holds = os.path.expanduser("~/.rb/holds")
    for hold in os.listdir(holds) if os.path.isdir(holds) else ():
        with open(os.path.join(holds, hold, "path")) as handle:
            prefix = handle.read().strip()
        files = os.path.join(holds, hold, "files")
        for directory, _, names in os.walk(files):
            for name in names:
                source = os.path.join(directory, name)
                held[prefix + "/" + os.path.relpath(source, files)] = source
    for prefix in owned:
        good = os.path.expanduser("~/.rb/good/" + prefix)
        if prefix.endswith("📸️remodel"):
            if os.path.isdir(good):
                walk(good, os.path.join(copy, prefix), prefix, left=held)
                print("remodel from the last compiled state: " + open(os.path.expanduser("~/.rb/good/stamp")).read().strip())
            else:
                print("remodel kept: no compiled state at ~/.rb/good")
        else:
            walk(os.path.join(live, prefix), os.path.join(copy, prefix), prefix, left=held)
            prune(prefix)
    for key, source in held.items():
        os.makedirs(os.path.dirname(os.path.join(copy, key)), exist_ok=True)
        place(source, os.path.join(copy, key), key)
    print(f"held files: {len(held)}")
    place(os.path.join(live, "node_modules"), os.path.join(copy, "node_modules"), "node_modules")
    for directory, names, _ in os.walk(live):
        names[:] = [name for name in names if name not in (".git", ".cache", ".🧬semio", "target", "🗑️generated")]
        if "node_modules" in names:
            names.remove("node_modules")
            source = os.path.join(directory, "node_modules")
            relative = os.path.relpath(source, live)
            if source != os.path.join(live, "node_modules") and os.path.islink(source) and os.path.isdir(os.path.join(copy, os.path.dirname(relative))):
                place(source, os.path.join(copy, relative), relative)
    pending = set(used)
    while pending:
        identity = pending.pop()
        destination = os.path.join(copy, ".deps", identity)
        if not os.path.isdir(destination):
            known = set(used)
            walk(os.path.join(dependencies, identity), destination, ".deps/" + identity, whole=True)
            pending |= used - known
    config = ".🧬semio/🦑️repo/📋️config.toml"
    os.makedirs(os.path.join(copy, os.path.dirname(config)), exist_ok=True)
    place(os.path.join(live, config), os.path.join(copy, config), config)

for directory, names, files in os.walk(os.path.join(live, "🧰️framework")):
    names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated")]
    for name in files:
        if name.endswith((".ts", ".tsx", ".css")):
            key = os.path.relpath(os.path.join(directory, name), live)
            os.makedirs(os.path.dirname(os.path.join(copy, key)), exist_ok=True)
            place(os.path.join(live, key), os.path.join(copy, key), key)

for key in current:
    os.makedirs(os.path.dirname(os.path.join(copy, key)), exist_ok=True)
    place(os.path.join(live, key), os.path.join(copy, key), "current:" + key)

for prefix in filled:
    for directory, names, files in os.walk(os.path.join(live, prefix)):
        names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated")]
        for name in files:
            relative = os.path.relpath(os.path.join(directory, name), live)
            if not os.path.lexists(os.path.join(copy, relative)):
                os.makedirs(os.path.dirname(os.path.join(copy, relative)), exist_ok=True)
                place(os.path.join(live, relative), os.path.join(copy, relative), "filled:" + relative)

for missing, standin in standins.items():
    destination = os.path.join(copy, missing)
    arrived = os.path.join(live, missing)
    source = arrived if os.path.exists(arrived) else os.path.join(os.path.dirname(os.path.abspath(__file__)), standin)
    os.makedirs(os.path.dirname(destination), exist_ok=True)
    shutil.copyfile(source, destination)
    print(("original arrived: " if source == arrived else "stand-in: ") + missing)

registry = os.path.join(copy, elements + "🛠️ShellHelpers/🎛️command-registry/🟦️.tsx")
with open(registry, encoding="utf8") as handle:
    text = handle.read()
second = 'import { FRAMEWORK_SETTINGS_KEYBINDINGS_TAB_ID, FRAMEWORK_SETTINGS_PANEL_ID } from'
if 'FRAMEWORK_SETTINGS_DEFAULT_APPS_TAB_ID, FRAMEWORK_SETTINGS_PANEL_ID }' in text and second in text:
    os.remove(registry)
    with open(registry, "w", encoding="utf8") as handle:
        handle.write(text.replace(second, "import { FRAMEWORK_SETTINGS_KEYBINDINGS_TAB_ID } from"))
    print("duplicate import merged in the copy: command-registry")

with open(manifest_path, "w") as handle:
    json.dump(manifest, handle)
print(json.dumps(counts))
