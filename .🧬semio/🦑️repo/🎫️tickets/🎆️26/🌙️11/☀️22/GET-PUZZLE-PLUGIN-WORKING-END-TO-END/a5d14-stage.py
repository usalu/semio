#!/usr/bin/env python3
"""Assembles the 5D landing set from the checked scratch copies: usage a5d14-stage.py <scratch b dir> <pkg2 dir> <stage dir>. Writes <stage>/files/<repo path> and <stage>/delete.list, nothing in the product."""
import pathlib, re, shutil, sys, hashlib
b = pathlib.Path(sys.argv[1]); pk2 = pathlib.Path(sys.argv[2]); st = pathlib.Path(sys.argv[3])
here = pathlib.Path(__file__).resolve().parent; wip = here / "ready/m5d13-wip"
M5 = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations"
EN = M5 + "/⚙️retained-engine"; RT = M5 + "/🧳️retained"
shutil.rmtree(st, ignore_errors=True)
def put(rel, text):
    p = st / "files" / rel; p.parent.mkdir(parents=True, exist_ok=True); p.write_text(text)
def rep(t, a, c, n=1):
    assert t.count(a) == n, (a, t.count(a)); return t.replace(a, c)
eng = b / "engine"
lib = (eng / "lib.rs").read_text()
lib = re.sub(r'#\[path = "[^"]*🧬️mutations/🔀️splice-scene-rows/🦀️.rs"\]', '#[path = "../🔀️splice-scene-rows/🦀️.rs"]', lib)
lib = re.sub(r'#\[path = "[^"]*🧬️mutations/🔀️splice-scene-row-batch/🦀️.rs"\]', '#[path = "../🔀️splice-scene-row-batch/🦀️.rs"]', lib)
lib = rep(lib, '#[path = "core.rs"]', '#[path = "🧱️core/🦀️.rs"]')
lib = rep(lib, "pub mod standards{pub mod v1{pub mod subsets{pub mod any{pub mod schema{", '#[path = "."]\npub mod standards{#[path = "."]pub mod v1{#[path = "."]pub mod subsets{#[path = "."]pub mod any{#[path = "."]pub mod schema{')
lib = rep(lib, "    pub mod mutations{", '    #[path = "."]\n    pub mod mutations{')
assert "/home/deck" not in lib
put(EN + "/🦀️.rs", lib)
core = (eng / "core.rs").read_text()
core = rep(core, '#[path="🪜️listed/🦀️.rs"]', '#[path="../🪜️listed/🦀️.rs"]'); core = rep(core, '#[path="seam.rs"]', '#[path="../🧭️seam/🦀️.rs"]')
put(EN + "/🧱️core/🦀️.rs", core)
put(EN + "/🧭️seam/🦀️.rs", (eng / "seam.rs").read_text())
put(EN + "/🪜️listed/🦀️.rs", (eng / "🪜️listed/🦀️.rs").read_text())
put(EN + "/🪜️listed/🔀️spliced/🦀️.rs", (eng / "🪜️listed/🔀️spliced/🦀️.rs").read_text())
put(EN + "/✋️selection/🦀️.rs", (eng / "✋️selection/🦀️.rs").read_text())
put(EN + "/📦️packages/🦀️rust/Cargo.toml", (b / "engine-product-Cargo.toml").read_text())
put(RT + "/🦀️.rs", (b / "variants.rs").read_text())
put(RT + "/🧱️leaves/🦀️.rs", (wip / "🧱️leaves/🦀️.rs").read_text())
put(RT + "/🧪️tests/🦀️.rs", (wip / "🧪️tests/🦀️.rs").read_text())
put(RT + "/🧪️tests/🔣️.json", (pk2 / "cases.json").read_text())
sel = (pk2 / "sel_tests.rs").read_text(); sel = rep(sel, 'include_str!("selection-cases.json")', 'include_str!("🔣️.json")')
put(RT + "/🧪️tests/✋️selection/🦀️.rs", sel)
put(RT + "/🧪️tests/✋️selection/🔣️.json", (pk2 / "selection-cases.json").read_text())
(st / "delete.list").write_text(RT + "/🪜️listed/🦀️.rs\n" + RT + "/🪜️listed/🔀️spliced/🦀️.rs\n")
for p in (st / "files").rglob("*"):
    if p.is_file() and "/home/deck" in p.read_text() or "🎫️tickets" in (p.read_text() if p.is_file() else ""): print("REFUSED path text in", p)
print("staged", sum(1 for p in (st / "files").rglob("*") if p.is_file()), "files")
