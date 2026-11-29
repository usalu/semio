#!/usr/bin/env python3
import os, re, sys, pathlib

A = pathlib.Path("/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d")
TESTS = A / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests"
BASE = TESTS / "🔬️host-admission/📦️packages/🦀️rust"
OUT = pathlib.Path(os.environ["STAGE"]) if os.environ.get("STAGE") else TESTS
PREFIX = "semio-s-artifact-puzzle-5d-"
GROUPS = [
    ("🔬️fill", "fill-tests", ["🧠️precompute/🪣️fill", "🧠️precompute/🖌️brush"]),
    ("🔬️panels", "panels-tests", ["📌️panels/"]),
    ("🔬️board2d", "board2d-tests", ["🎭️modes/✏️edit/🪟️windows/◻️2d", "🎭️modes/✏️edit/🧪️tests"]),
    ("🔬️world3d", "world3d-tests", ["🎭️modes/✏️edit/🪟️windows/🧊️3d"]),
    ("🔬️gesture-kinds", "gesture-kinds-tests", ["🔬️gesture-kinds"]),
]
MOUNT = re.compile(r"( *)#\[cfg\(test\)\]\n *#\[path = \"([^\"]+)\"\]\n *pub mod (\w+);\n")


def main():
    mirror = (BASE / "🪞️mirror/🦀️.rs").read_text()
    manifest = (BASE / "Cargo.toml").read_text()
    root = (BASE / "🦀️.rs").read_text()
    moved = {g[0]: [] for g in GROUPS}
    for m in MOUNT.finditer(mirror):
        path = m.group(2)
        for dirname, _, keys in GROUPS:
            if any(k in path for k in keys):
                moved[dirname].append(m.group(0))
    stripped = mirror
    for blocks in moved.values():
        for b in blocks:
            stripped = stripped.replace(b, "")
    for dirname, suffix, keys in GROUPS:
        keep = {b for b in moved[dirname]}
        mine = mirror
        for d2, blocks in moved.items():
            if d2 == dirname:
                continue
            for b in blocks:
                mine = mine.replace(b, "")
        mine = mine.replace(
            "        #[cfg(test)]\n        #[path = \"../../../🦀️.rs\"]\n        pub mod host_admission_tests;\n", ""
        )
        mine = re.sub(r"        #\[path = \"\.\"\]\n        pub mod wasm \{.*?\n        \}\n\n", "", mine, flags=re.S)
        if not keep:
            sys.exit("no mounts for " + dirname)
        crate = OUT / dirname / "📦️packages/🦀️rust"
        (crate / "🪞️mirror").mkdir(parents=True, exist_ok=True)
        (crate / "🪞️mirror/🦀️.rs").write_text(mine)
        name = PREFIX + suffix
        m2 = manifest.replace("semio-s-artifact-puzzle-5d-host-admission-tests", name).replace(
            "host-admission-tests", suffix
        )
        m2 = m2.replace(
            "[lib]\npath", "[lib]\npath"
        )
        (crate / "Cargo.toml").write_text(m2)
        r2 = root.replace("host-admission-tests", suffix)
        (crate / "🦀️.rs").write_text(r2)
    (OUT / "🔬️host-admission/📦️packages/🦀️rust/🪞️mirror").mkdir(parents=True, exist_ok=True)
    (OUT / "🔬️host-admission/📦️packages/🦀️rust/🪞️mirror/🦀️.rs").write_text(stripped)
    print({k: len(v) for k, v in moved.items()})


main()
