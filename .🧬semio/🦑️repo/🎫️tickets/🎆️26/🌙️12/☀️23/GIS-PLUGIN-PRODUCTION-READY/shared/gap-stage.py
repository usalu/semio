"""🕳️ Builds a stage that is never landed: placeholder crates for workspace path dependencies whose folders have not been replicated to this machine, and the `fill-ins` for source files that arrived in an older version: a whole file until the live one holds `marker`, or a replacement while the live one holds `find`.

Usage: gap-stage.py <repository> <output stage> [<stage to copy first>]. Prints the number of placeholders and fill-ins."""
import hashlib, json, os, pathlib, shutil, sys
from pip._vendor import tomli

root, out = pathlib.Path(sys.argv[1]).resolve(), pathlib.Path(sys.argv[2])
source = pathlib.Path(sys.argv[3]) if len(sys.argv) > 3 else None
shutil.rmtree(out, ignore_errors=True)
if source:
    shutil.copytree(source, out)
else:
    (out / "tree").mkdir(parents=True)
    (out / "base").mkdir()
    (out / "stage.json").write_text(json.dumps({"version": 1, "id": "gap", "lane": "agent", "title": "", "bases": {}, "deletes": []}, indent=1))
staged = lambda path: (out / "tree" / path).exists() or (root / path).exists()
count = 0
for area in ("🧰️framework", "✏️s", "🌎️hub"):
    for folder, names, files in os.walk(root / area):
        names[:] = [name for name in names if name not in ("node_modules", "target", "🗑️generated")]
        if "Cargo.toml" not in files:
            continue
        text = pathlib.Path(folder, "Cargo.toml").read_text()
        if "[workspace" not in text:
            continue
        for name, spec in tomli.loads(text).get("workspace", {}).get("dependencies", {}).items():
            if not isinstance(spec, dict) or "path" not in spec:
                continue
            crate = pathlib.Path(os.path.normpath(os.path.join(folder, spec["path"]))).relative_to(root)
            if staged(crate / "Cargo.toml"):
                continue
            target = out / "tree" / crate
            target.mkdir(parents=True)
            up = os.path.relpath(folder, root / crate)
            (target / "Cargo.toml").write_text(f'[package]\nworkspace = "{up}"\nname = "{spec.get("package", name)}"\nversion.workspace = true\nedition.workspace = true\n\n[lib]\npath = "placeholder.rs"\n\n[features]\ntestkit = []\n')
            (target / "placeholder.rs").write_text('compile_error!("this crate has not been replicated to this machine");\n')
            count += 1
            print(name, file=sys.stderr)
fill_ins = pathlib.Path(__file__).resolve().parent / "fill-ins"
note = json.loads((out / "stage.json").read_text())
for row in json.loads((fill_ins / "🔣️.json").read_text()):
    live = root / row["path"]
    text = live.read_text() if live.exists() else ""
    if row.get("until") and (root / row["until"]["path"]).exists() and row["until"]["text"] in (root / row["until"]["path"]).read_text():
        continue
    if (row["find"] not in text) if "find" in row else (row.get("marker", "\0") in text):
        continue
    target = out / "tree" / row["path"]
    target.parent.mkdir(parents=True, exist_ok=True)
    target.write_text(text.replace(row["find"], row["replace"]) if "find" in row else (fill_ins / row["source"]).read_text())
    if live.exists():
        digest = hashlib.sha256(live.read_bytes()).hexdigest()
        shutil.copyfile(live, out / "base" / digest)
        note["bases"][row["path"]] = digest
    count += 1
    print(row["path"], file=sys.stderr)
(out / "stage.json").write_text(json.dumps(note, ensure_ascii=False, indent=1))
print(count)
