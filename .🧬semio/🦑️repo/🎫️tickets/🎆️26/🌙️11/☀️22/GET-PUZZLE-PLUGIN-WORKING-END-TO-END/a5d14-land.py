#!/usr/bin/env python3
"""🛬️ Lands the 5D retained engine: usage a5d14-land.py record|check|save|restore. Full files come from ready/m5d14-final/files (base md5 checked), the registrations are patched into the CURRENT text of the live files with asserted anchors, every replaced file is backed up first."""
import hashlib, json, pathlib, shutil, subprocess, sys
here = pathlib.Path(__file__).resolve().parent
root = pathlib.Path(subprocess.check_output(["git", "-C", str(here), "rev-parse", "--show-toplevel"], text=True).strip())
st = here / "ready/m5d14-final"; bk = here / "🗑️generated/a5d14-backup"
A5 = "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/🖐️5d"; S5 = A5 + "/🏅️standards/🔖️1/🪆️subsets/✳️any"; M5 = S5 + "/🧬️schema/🧬️mutations"
HOST = M5 + "/🌱create-part/🧪️tests/🌱️appends-part-c/📦️packages/🦀️rust"
EN = "🧬️schema/🧬️mutations/⚙️retained-engine/📦️packages/🦀️rust"
NAME = "semio-s-artifact-puzzle-5d-retained-engine"
def md5(p): return hashlib.md5(p.read_bytes()).hexdigest() if p.exists() else "ABSENT"
def full(): return sorted(str(p.relative_to(st / "files")) for p in (st / "files").rglob("*") if p.is_file())
def deletes(): return [l for l in (st / "delete.list").read_text().splitlines() if l]
def bases(): return dict(l.split(" ", 1)[::-1] for l in (st / "base.md5").read_text().splitlines() if l)

def patch_mirror(t):
    if "mod retained;" in t: return t
    a = '                        #[path = "../../../../../../🔀️splice-scene-rows/🦀️.rs"]\n                        pub mod splice_scene_rows;\n                        #[path = "../../../../../../🔀️splice-scene-row-batch/🦀️.rs"]\n                        pub mod splice_scene_row_batch;\n'
    b = '                        pub use engine::standards::v1::subsets::any::schema::mutations::splice_scene_rows;\n                        pub use engine::standards::v1::subsets::any::schema::mutations::splice_scene_row_batch;\n'
    assert t.count(a) == 1, "mirror: splice mounts"
    t = t.replace(a, b)
    m = 'pub mod mutations {\n                        #[path = "../../../../../../🦀️.rs"]\n                        mod component;\n                        pub use component::*;\n'
    assert t.count(m) == 1, "mirror: component"
    k = "                    pub use semio_s_artifact_puzzle_5d_diff::standards::v1::subsets::any::schema::diff;\n"
    assert t.count(k) == 1, "mirror: diff"
    t = t.replace(k, k + "                    pub use semio_s_artifact_puzzle_5d_kind_catalogs::standards::v1::subsets::any::schema::kind_catalogs;\n")
    return t.replace(m, m + '                        #[path = "../../../../../../🧳️retained/🦀️.rs"]\n                        mod retained;\n                        pub use retained::Puzzle5dMutationPreparation;\n')
def patch_host(t):
    if "name = \"retained-mutation\"" in t: return t
    a = "semio-s-artifact-puzzle-5d-mut-any-part2d = { path = \"../../../../../🧱️part2d-leaves/📦️packages/🦀️rust\" }\n"
    assert t.count(a) == 1, "host: part2d dep"
    t = t.replace(a, a + 'engine = { path = "../../../../../⚙️retained-engine/📦️packages/🦀️rust", package = "%s" }\n' % NAME)
    f = 'testkit = ["'
    assert t.count(f) == 1, "host: features"
    t = t.replace(f, 'testkit = ["engine/testkit", "')
    d = "[dev-dependencies]\n"
    assert t.count(d) == 1, "host: dev-dependencies"
    t = t.replace(d, d + 'semio-framework-value-clone-source-testing = { path = "../../../../../../../../../../../../../../../../🧰️framework/🔨️modules/🌱️value/🧬️retained-clone/🔗️source/🧪️testing/📦️packages/🦀️rust" }\n')
    return t.rstrip("\n") + '\n\n[[test]]\nname = "retained-mutation"\nrequired-features = ["testkit"]\npath = "../../../../../🧳️retained/🧪️tests/🦀️.rs"\n\n[[test]]\nname = "selection"\nrequired-features = ["testkit"]\npath = "../../../../../🧳️retained/🧪️tests/✋️selection/🦀️.rs"\n'
def patch_ws(t):
    if NAME in t: return t
    a = '    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️part2d-leaves/📦️packages/🦀️rust",\n'
    assert t.count(a) == 1, "ws: member"
    t = t.replace(a, '    "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️retained-engine/📦️packages/🦀️rust",\n' + a)
    d = '[workspace.dependencies.semio-s-artifact-puzzle-5d-mut-any-part2d]\n'
    assert t.count(d) == 1, "ws: dependency"
    return t.replace(d, '[workspace.dependencies.%s]\npath = "🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️retained-engine/📦️packages/🦀️rust"\n\n' % NAME + d)
def patch_agg(t):
    if NAME in t: return t
    a = 'semio-s-artifact-puzzle-5d-mut-any-part2d = { path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/🧱️part2d-leaves/📦️packages/🦀️rust" }\n'
    assert t.count(a) == 1, "agg: dep"
    return t.replace(a, a + '%s = { path = "../../🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/🧬️mutations/⚙️retained-engine/📦️packages/🦀️rust" }\n' % NAME)
def patch_script(t):
    if NAME in t: return t
    a = '"semio-s-artifact-puzzle-5d-mut-any-part2d",'
    assert t.count(a) == 1, "script: packages"
    return t.replace(a, a + '"%s",' % NAME)
def patch_owners(t):
    if NAME in t: return t
    root_dir = M5 + "/⚙️retained-engine/📦️packages/🦀️rust"
    entry = '    {\n      "name": "%s",\n      "root": "%s",\n      "manifest": "%s/Cargo.toml",\n      "packages": []\n    },\n' % (NAME, root_dir, root_dir)
    return insert_after_entry(t, "semio-s-artifact-puzzle-5d-puzzle5d", entry)
def insert_after_entry(t, name, entry):
    i = t.index('    {\n      "name": "%s",' % name); j = t.index("    },\n", i) + len("    },\n")
    return t[:j] + entry + t[j:]
PATCHES = [
    (HOST + "/🪞️mirror/🦀️.rs", patch_mirror), (HOST + "/Cargo.toml", patch_host),
    (A5 + "/Cargo.toml", patch_ws), (A5 + "/📦️packages/🦀️rust/Cargo.toml", patch_agg), (A5 + "/📦️packages/🦀️rust/📜️script.ts", patch_script),
    ("📋️build-owners.json", patch_owners),
]
def need_apply(): return [rel for rel, fn in PATCHES if fn((root / rel).read_text()) != (root / rel).read_text()]

cmd = sys.argv[1] if len(sys.argv) > 1 else ""
if cmd == "record":
    (st / "base.md5").write_text("".join("%s %s\n" % (md5(root / r), r) for r in full() + deletes()))
    print("recorded", len(full()) + len(deletes()))
elif cmd in ("check", "save"):
    ok = True; b = bases()
    for r in full() + deletes():
        if md5(root / r) != b[r]:
            if r in full() and md5(root / r) == hashlib.md5((st / "files" / r).read_bytes()).hexdigest(): continue
            print("BASE MISMATCH", r); ok = False
    for rel, fn in PATCHES:
        try: fn((root / rel).read_text())
        except AssertionError as e: print("ANCHOR MISSING", rel, e); ok = False
    for p in (st / "files").rglob("*"):
        if p.is_file() and any(s in p.read_text() for s in ("/home/deck", "🎫️tickets", "🗑️generated")): print("REFUSED ticket or absolute path in", p); ok = False
    if not ok: print("not saving"); sys.exit(1)
    if cmd == "check": print("all bases and anchors ok"); sys.exit(0)
    shutil.rmtree(bk, ignore_errors=True); (bk / "old").mkdir(parents=True); created = []
    touched = [r for r in full() + deletes()] + [rel for rel, _ in PATCHES] + [A5 + "/Cargo.lock"]
    for r in touched:
        p = root / r
        if p.exists(): (bk / "old" / r).parent.mkdir(parents=True, exist_ok=True); shutil.copy2(p, bk / "old" / r)
        else: created.append(r)
    (bk / "created.list").write_text("\n".join(created))
    for r in full():
        d = root / r; d.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(st / "files" / r, d)
    for r in deletes():
        if (root / r).exists(): (root / r).unlink()
    for rel, fn in PATCHES:
        p = root / rel; t = p.read_text(); n = fn(t)
        if n != t: p.write_text(n)
    print("saved; backup in", bk)
elif cmd == "restore":
    for p in sorted((bk / "old").rglob("*")):
        if p.is_file(): d = root / p.relative_to(bk / "old"); d.parent.mkdir(parents=True, exist_ok=True); shutil.copy2(p, d)
    for r in (bk / "created.list").read_text().splitlines():
        if r and (root / r).exists(): (root / r).unlink()
    print("restored")
else:
    print(__doc__); sys.exit(1)
