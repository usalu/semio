"""Stages files into STAGE-LARGE in the `repo stage`/`repo land` layout: `take <path>...` records each live file as base and copies it into the tree (a missing file is new)."""
import hashlib, json, pathlib, shutil, sys
ticket = pathlib.Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "CLAUDE.md").is_file())
stage = ticket / "STAGE-LARGE"
manifest = stage / "stage.json"
data = json.loads(manifest.read_text()) if manifest.exists() else {"version": 1, "id": "STAGE-LARGE", "lane": "agent", "title": "", "bases": {}, "deletes": []}
for name in sys.argv[2:]:
    live, copy = root / name, stage / "tree" / name
    if copy.exists():
        continue
    copy.parent.mkdir(parents=True, exist_ok=True)
    if live.exists():
        content = live.read_bytes()
        digest = hashlib.sha256(content).hexdigest()
        data["bases"][name] = digest
        (stage / "base" / digest).write_bytes(content)
        shutil.copyfile(live, copy)
    else:
        data["bases"][name] = None
manifest.write_text(json.dumps(data, indent=1, ensure_ascii=False))
