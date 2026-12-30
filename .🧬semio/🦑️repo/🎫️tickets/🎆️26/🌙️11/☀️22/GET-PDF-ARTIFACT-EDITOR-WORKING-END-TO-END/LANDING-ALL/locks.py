#!/usr/bin/env python3
"""🔒️ Appends the `Cargo.lock` hunks of steps 27, 29 and 33 to their corrected patch copies, so `land.py` lands the lock files with the manifests.

`python3 -I locks.py` rewrites the lock sections of the three copies from the live lock files; run it again when `land.py check` refuses a lock hunk. It refuses once a step has landed.
"""
import difflib, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
TICKET = HERE.parent
ROOT = next(folder for folder in TICKET.parents if (folder / "CLAUDE.md").is_file())
SERVICES = ["✏️s/🧑‍💻dev/💡️services/Cargo.lock", "✏️s/🧑‍💻dev/🎭️variants/🌍️gis/💡️services/Cargo.lock"]
STEPS = [
    (27, "wgpu-media-drop", None, [("semio-renderer-wgpu-shell-pointer", "semio-renderer-wgpu-canvas2d-host", ["Cargo.lock", *SERVICES])]),
    (29, "wgpu-native-media", None, [("semio-ui-wgpu-hosting", "semio-framework-pixels", ["Cargo.lock", "🧰️framework/Cargo.lock", *SERVICES]), ("semio-renderer-wgpu-shell-doc-open", "semio-ui-wgpu-hosting", ["Cargo.lock", *SERVICES])]),
    (33, "1-hub-admission", "ATOMIC-ADMISSION/1-hub-admission.patch", [("semio-hub-hostile-input-laws", "semio-os-kernel-db-storage", ["🌎️hub/Cargo.lock"])]),
]
MARK = "# 🔒️ Cargo.lock\n"


def with_dependency(text, package, dependency, lock):
    blocks = text.split("\n\n")
    at = [index for index, block in enumerate(blocks) if f'\nname = "{package}"\n' in f"\n{block}\n"]
    if len(at) != 1 or f'name = "{dependency}"\n' not in text:
        sys.exit(f"{lock}: {package} or {dependency} is not one known package")
    block = blocks[at[0]]
    found = re.search(r"dependencies = \[\n(.*?)\n\]", block, re.S)
    if not found:
        sys.exit(f"{lock}: {package} has no dependency list")
    lines = found.group(1).split("\n")
    line = f' "{dependency}",'
    if line in lines:
        return text
    blocks[at[0]] = block[: found.start(1)] + "\n".join(sorted([*lines, line], key=lambda item: item.strip(' ",'))) + block[found.end(1) :]
    return "\n\n".join(blocks)


def main():
    record = HERE / "landed.json"
    landed = {step for entry in json.loads(record.read_text(encoding="utf-8")) for step in entry["steps"]} if record.is_file() else set()
    current = {}
    for step, stem, original, edits in STEPS:
        if step in landed:
            sys.exit(f"step {step} has landed")
        before = {}
        for package, dependency, locks in edits:
            for lock in locks:
                text = current.setdefault(lock, (ROOT / lock).read_text(encoding="utf-8"))
                before.setdefault(lock, text)
                current[lock] = with_dependency(text, package, dependency, lock)
        hunks = "".join("".join(difflib.unified_diff(text.splitlines(True), current[lock].splitlines(True), f"a/{lock}", f"b/{lock}")) for lock, text in before.items())
        target = HERE / f"{stem}.landing.patch"
        source = target if target.is_file() else TICKET / original
        body = source.read_text(encoding="utf-8").split(MARK)[0]
        target.write_text(body + MARK + hunks, encoding="utf-8")
        print(f"step {step}: {target.name}, {len(before)} lock files")


main()
