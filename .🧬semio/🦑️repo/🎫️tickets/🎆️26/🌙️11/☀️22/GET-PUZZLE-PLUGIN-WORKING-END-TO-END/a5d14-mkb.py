#!/usr/bin/env python3
"""Builds the scratch packages of the split engine: usage a5d14-mkb.py <b dir> <pkg2 dir>. Engine crate in <b>/engine, enum-side package in <b>/pkg."""
import pathlib, re, shutil, sys
b = pathlib.Path(sys.argv[1]); pk2 = pathlib.Path(sys.argv[2]); here = pathlib.Path(__file__).resolve().parent
seam = here / "🗑️generated/eng13-seam"; wip = here / "ready/m5d13-wip"
eng = b / "engine"; pkg = b / "pkg"; pkg.mkdir(exist_ok=True)
sel_idx = "/home/deck/semio/🧰️framework/🔨️modules/📡️replication/🎮️mutation/🧳️retained/🔎️selection-index/📦️packages/🦀️rust"
t = (seam / "engine/Cargo.toml").read_text().replace("eng13-seam-engine", "a5d14-b-engine")
t = t.replace("[dependencies]\n", f'[dependencies]\nsemio-framework-replication-retained-selection-index = {{ path = "{sel_idx}" }}\n', 1)
(eng / "Cargo.toml").write_text(t)
shutil.copy(seam / "engine/lib.rs", eng / "lib.rs"); shutil.copy(seam / "engine/Cargo.lock", eng / "Cargo.lock")
(eng / "tests.rs").write_text("")
c = (pk2 / "Cargo.toml").read_text().replace("testkit = [\"semio-s-artifact-puzzle-5d-diff/testkit\"","testkit = [\"engine/testkit\", \"semio-s-artifact-puzzle-5d-diff/testkit\"",1).replace("sel5d13-mutations", "a5d14-b-mutations")
c = c.replace("[dependencies]\n", f'[dependencies]\nengine = {{ path = "{eng}", package = "a5d14-b-engine" }}\n', 1)
c = c.replace(str(pk2), str(pkg)).replace('path = "lib.rs"', f'path = "{pkg}/lib.rs"')
(pkg / "Cargo.toml").write_text(c)
shutil.copy(pk2 / "Cargo.lock", pkg / "Cargo.lock")
for n in ("cases.json", "selection-cases.json", "tests.rs", "sel_tests.rs"): shutil.copy(pk2 / n, pkg / n)
(pkg / "🧱️leaves").mkdir(exist_ok=True); shutil.copy(wip / "🧱️leaves/🦀️.rs", pkg / "🧱️leaves/🦀️.rs")
shutil.copy(b / "variants.rs", pkg / "retained.rs")
m = (pk2 / "mirror.rs").read_text()
m = m.replace(str(pk2) + "/engine.rs", str(pkg) + "/retained.rs")
m, n = re.subn(r'( *)#\[path = "[^"]*🔀️splice-scene-rows/🦀️.rs"\]\n *pub mod splice_scene_rows;\n *#\[path = "[^"]*🔀️splice-scene-row-batch/🦀️.rs"\]\n *pub mod splice_scene_row_batch;', r'\1pub use engine::standards::v1::subsets::any::schema::mutations::splice_scene_rows;\n\1pub use engine::standards::v1::subsets::any::schema::mutations::splice_scene_row_batch;', m)
assert n == 1, n
(pkg / "mirror.rs").write_text(m)
l = (pk2 / "lib.rs").read_text().replace(str(pk2), str(pkg)); (pkg / "lib.rs").write_text(l)
print("ok")
