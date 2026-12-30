"""🪢️ Wires what sync holds back into the dashboard's first screen. Run after glance.py and apply.py.
Without a target nothing is written: `--check` (the default), `--apply` for the live tree, `--root DIR` for a copy of the tree.

Usage / Aufruf: python3 -B stalled.py [--check | --apply | --root DIR]"""
import argparse, json, pathlib

parser = argparse.ArgumentParser(allow_abbrev=False)
choice = parser.add_mutually_exclusive_group()
choice.add_argument("--check", action="store_true")
choice.add_argument("--apply", action="store_true")
choice.add_argument("--root", type=pathlib.Path, metavar="DIR")
args = parser.parse_args()
HERE = pathlib.Path(__file__).resolve().parent
ROOT = args.root.resolve() if args.root else next(p for p in HERE.parents if (p / "🧰️framework").is_dir())
D = ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🎛️dashboard"
T = D / "🖥️terminal"
pending = {}


def edit(path, old, new):
    text = pending.get(path) or path.read_text(encoding="utf-8")
    if new in text:
        return
    if text.count(old) != 1:
        raise SystemExit(f"{path.relative_to(ROOT)}: {text.count(old)}× {old[:80]!r}; run glance.py first / zuerst glance.py ausführen")
    pending[path] = text.replace(old, new)


for source in sorted((HERE / "stalled/files").rglob("*")):
    if source.is_file():
        target = ROOT / source.relative_to(HERE / "stalled/files")
        if not target.exists():
            pending[target] = source.read_text(encoding="utf-8")

edit(T / "🚧️blockers-view/🦀️.rs", '#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;', '#[path = "🪢️replica/🦀️.rs"]\npub mod replica;\n\n#[cfg(test)]\n#[path = "🧪️tests/🦀️.rs"]\nmod tests;')

manifest = T / "🚧️blockers-view/📦️packages/🦀️rust/Cargo.toml"
edit(manifest, "semio-ui-tui-core = {", "serde = { workspace = true }\nsemio-ui-tui-core = {")

v = T / "🧭️views/🦀️.rs"
edit(v, "needs: Vec<work::Need>, pub revision: u64 }", "needs: Vec<work::Need>, holds: Option<blockers::replica::Reader>, held: blockers::replica::Records, pub revision: u64 }")
edit(v, "        self.glance.blockers = blockers::Reader::start(&self.root, wake()).ok();\n", "        self.glance.blockers = blockers::Reader::start(&self.root, wake()).ok();\n        self.glance.holds = blockers::replica::Reader::start(&self.root, wake()).ok();\n")
edit(v, "        if changed { self.glance.revision += 1; }\n", "        while let Some(records) = self.glance.holds.as_ref().and_then(blockers::replica::Reader::poll) { self.glance.held = records; changed = true; }\n        if changed { self.glance.revision += 1; }\n")
edit(v, """        let Some(snapshot) = &self.glance.snapshot else { return Vec::new() };
        work::glance(snapshot, &self.glance.needs, self.locale.as_str(), width).into_iter().map(|row| (row.text, RowAction::Work(row.act))).collect()""", """        let mut rows: Vec<(String, RowAction)> = blockers::replica::rows(&self.glance.held, self.locale.as_str(), width).into_iter().map(|text| (text, RowAction::None)).collect();
        if let Some(snapshot) = &self.glance.snapshot {
            rows.extend(work::glance(snapshot, &self.glance.needs, self.locale.as_str(), width).into_iter().map(|row| (row.text, RowAction::Work(row.act))));
        }
        rows""")

policy = T / "🧪️tests/🚦️blocking/🔣️.json"
text = pending.get(policy) or policy.read_text(encoding="utf-8")
if "🪢️replica" not in text:
    declared = json.loads(text)
    name = "🖥️terminal/🚧️blockers-view/🪢️replica/🦀️.rs"
    added = [{"file": name, "function": "record", "calls": ["File::", "fs::"], "place": "background", "note": "the holds reader thread"},
             {"file": name, "function": "run", "calls": [".is_dir()", ".recv_timeout(", "Watch::start("], "place": "background", "note": "the holds reader thread"}]
    anchor = '"allowed": [\n'
    if text.count(anchor) != 1:
        raise SystemExit("blocking policy: no allowed list / keine allowed-Liste")
    pending[policy] = text.replace(anchor, anchor + "".join("    " + json.dumps(entry, ensure_ascii=False) + ",\n" for entry in added))
    assert len(json.loads(pending[policy])["allowed"]) == len(declared["allowed"]) + 2

if args.apply or args.root:
    for path, text in pending.items():
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(text, encoding="utf-8")
print(f"{'changed' if args.apply or args.root else 'would change'} {len(pending)} files")
