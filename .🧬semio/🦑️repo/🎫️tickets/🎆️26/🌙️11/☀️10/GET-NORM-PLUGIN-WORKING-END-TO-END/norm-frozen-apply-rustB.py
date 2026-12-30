"""🧊️ Overlays the eight shared-package fix files onto the frozen norm tree, then prints the test command.

Run only on the coordinator's go: python3 -I norm-frozen-apply-rustB.py [--check|--restore]
--check verifies and changes nothing.
--arena overlays the five app-surface test files that admit the UI arena (test units only); --restore-arena puts them back.
--dispatch overlays the strict index and position contract (dispatch, its tests, the bridge macro); --restore-dispatch puts them back. --restore puts the saved old files back with new time stamps.
"""

import filecmp
import os
import re
import shutil
import subprocess
import sys

TICKET = os.path.dirname(os.path.abspath(__file__))
LIVE = os.path.abspath(os.path.join(TICKET, *[".."] * 7))
FROZEN = os.path.expanduser("~/norm-frozen")
BACKUP = os.path.expanduser("~/norm-frozen-backup-rustB")
NORM = "✏️s/🔌️plugins/📕️norm"
SURFACE = NORM + "/📇️registry/🧬️contract/🖥️app-surface/"
FIXES = sorted(
    SURFACE + name
    for name in (
        "⌨️command-args-and-dispatch/🦀️.rs",
        "⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs",
        "🏭️command-and-tool-job-macros/🦀️.rs",
        "🗂️design-case-surface/✏️case-edits/🧪️tests/🔬️unit/🦀️.rs",
        "🧪️tests/🔬️unit/🦀️.rs",
        "🧰️entity-editing/🧪️tests/🦀️.rs",
        "🧵️retained-commands/📸️evaluation-read/🧪️tests/🦀️.rs",
        "🪟️visual-windows/🧾️properties/🧪️tests/🔬️unit/🦀️.rs",
    )
)
ARENA = [SURFACE + name + "/🦀️.rs" for name in ("👁️viewer-surface/🧪️tests", "🖐️handcrafted-panels/🧪️tests", "🧪️tests/🔬️inspection", "🧪️tests/🔬️viewport-panels", "🧪️tests/🔬️unit")]
ARENA_BACKUP = BACKUP + "-arena"
DISPATCH = [SURFACE + name for name in ("⌨️command-args-and-dispatch/🦀️.rs", "⌨️command-args-and-dispatch/🧪️tests/🔬️unit/🦀️.rs", "🏭️command-and-tool-job-macros/🦀️.rs")]
DISPATCH_BACKUP = BACKUP + "-dispatch"
PACKAGES = ["semio-s-plugin-norm-" + name for name in (
    "mechanics mechanics-applied structural-scene structural-scene-meshing structural-scene-case-kit "
    "structural-scene-foundation results-config viewport-config app-surface-live-editor app-surface-live-editor-tests "
    "app-surface app-surface-live-core app-surface-entity-editing app-surface-interaction-topology app-surface-panels "
    "app-surface-panels-inspection app-surface-themes app-surface-viewport3d"
).split()]
SKIPPED = {"target", ".cache", "node_modules"}


def walk(top):
    for root, folders, files in os.walk(top):
        folders[:] = [folder for folder in folders if folder not in SKIPPED]
        yield root, files


def modules():
    found = {}
    for root, files in walk(os.path.join(LIVE, NORM)):
        if "Cargo.toml" in files:
            with open(os.path.join(root, "Cargo.toml"), encoding="utf-8") as manifest:
                name = re.search(r'^name\s*=\s*"([^"]+)"', manifest.read(), re.M)
            if name and name.group(1) in PACKAGES:
                found[name.group(1)] = os.path.relpath(root.split("/📦️packages/")[0], LIVE)
    missing = sorted(set(PACKAGES) - set(found))
    if missing:
        sys.exit(f"packages not found: {missing}")
    return sorted(set(found.values()))


def differing():
    names = set()
    for module in modules():
        for tree in (LIVE, FROZEN):
            for root, files in walk(os.path.join(tree, module)):
                names.update(os.path.relpath(os.path.join(root, f), tree) for f in files if f.endswith((".rs", ".toml", ".json", ".lock")))
    return sorted(
        name for name in names
        if not (os.path.isfile(os.path.join(LIVE, name)) and os.path.isfile(os.path.join(FROZEN, name))
                and filecmp.cmp(os.path.join(LIVE, name), os.path.join(FROZEN, name), shallow=False))
    )


def users():
    table = subprocess.run(["ps", "-axo", "pid=,command="], capture_output=True, text=True, errors="replace", check=True).stdout
    return [line for line in table.splitlines()
            if "norm-frozen" in line and "norm-frozen-apply-rustB" not in line and re.search(r"cargo|rustc|unit-cache|norm-frozen-build", line)
            and not re.match(r"\s*\d+\s+\S*/(?:zsh|bash)\s+-c\s", line)]


def overlay(names, backup, title):
    pending = [name for name in names if not filecmp.cmp(os.path.join(LIVE, name), os.path.join(FROZEN, name), shallow=False)]
    for name in pending:
        saved = os.path.join(backup, name)
        if not os.path.exists(saved):
            os.makedirs(os.path.dirname(saved), exist_ok=True)
            shutil.copy2(os.path.join(FROZEN, name), saved)
        shutil.copyfile(os.path.join(LIVE, name), os.path.join(FROZEN, name))
    print(f"copied {len(pending)} of {len(names)} {title} files, old ones saved in {backup}")


def main():
    if not os.path.isfile(os.path.join(FROZEN, ".frozen-at")):
        sys.exit("no frozen tree")
    busy = users()
    if busy:
        sys.exit("the frozen tree is in use by:\n" + "\n".join(line[:200] for line in busy))
    if "--arena" in sys.argv[1:]:
        return overlay(ARENA, ARENA_BACKUP, "arena test")
    if "--dispatch" in sys.argv[1:]:
        return overlay(DISPATCH, DISPATCH_BACKUP, "dispatch")
    if "--restore-dispatch" in sys.argv[1:]:
        for name in DISPATCH:
            shutil.copyfile(os.path.join(DISPATCH_BACKUP, name), os.path.join(FROZEN, name))
        print(f"restored {len(DISPATCH)} dispatch files from {DISPATCH_BACKUP}")
        return
    if "--restore-arena" in sys.argv[1:]:
        for name in ARENA:
            shutil.copyfile(os.path.join(ARENA_BACKUP, name), os.path.join(FROZEN, name))
        print(f"restored {len(ARENA)} test files from {ARENA_BACKUP}")
        return
    if "--restore" in sys.argv[1:]:
        for name in FIXES:
            shutil.copyfile(os.path.join(BACKUP, name), os.path.join(FROZEN, name))
        print(f"restored {len(FIXES)} files from {BACKUP}")
        return
    before = differing()
    missing = sorted(set(FIXES) - set(before))
    if missing:
        sys.exit("fix files that no longer differ:\n" + "\n".join(missing))
    foreign = sorted(set(before) - set(FIXES))
    if foreign:
        print("other work in live, left out of the frozen tree:\n" + "\n".join(foreign))
    if "--check" in sys.argv[1:]:
        print("check passed: frozen tree unused, the eight fix files differ")
        return
    if os.path.exists(BACKUP):
        sys.exit(f"backup folder exists, not overwriting: {BACKUP}")
    for name in FIXES:
        os.makedirs(os.path.dirname(os.path.join(BACKUP, name)), exist_ok=True)
        shutil.copy2(os.path.join(FROZEN, name), os.path.join(BACKUP, name))
    for name in FIXES:
        shutil.copyfile(os.path.join(LIVE, name), os.path.join(FROZEN, name))
    after = differing()
    if after != foreign:
        sys.exit("still differing after the copy:\n" + "\n".join(after))
    print(f"applied {len(FIXES)} files, old ones saved in {BACKUP}")
    cargo = "repo cargo --store=shared --configuration=prototype --parallelism=12 --language=en --"
    shared = f"'{FROZEN}/{NORM}/Cargo.toml'"
    canary = f"'{FROZEN}/{NORM}/🗿️artifacts/🪵️en1995/Cargo.toml'"
    log = f"'{TICKET}/🗑️generated/rustB-frozen"
    packages = " ".join(f"-p {name}" for name in PACKAGES)
    libraries = "-p semio-s-plugin-norm-app-surface-live-core -p semio-s-plugin-norm-app-surface-live-editor"
    steps = (
        ("the two changed libraries", 1700, f"check --manifest-path {shared} {libraries} --lib --locked", "libraries"),
        ("one editor, the only kind of crate that expands the changed macro", 1700, f"check --manifest-path {canary} -p semio-s-artifact-norm-en1995-editor --lib --locked", "canary"),
        ("the shared batch", 1700, f"test --manifest-path {shared} {packages} --features semio-framework-value/testkit --no-fail-fast --all-targets --locked", "shared-norm"),
    )
    for title, memory, arguments, name in steps:
        print(f"# {title}")
        print(f"cd '{LIVE}' && SEMIO_OFFLOAD=distribute repo capacity run --memory={memory} --cpu=4 -- {cargo} {arguments} > {log}-{name}.txt' 2>&1")


if __name__ == "__main__":
    main()
