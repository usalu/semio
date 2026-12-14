from hashlib import sha256
import json
from pathlib import Path
import tomllib

workspace = Path.cwd()
stage = Path(__file__).parent / "🗑️generated" / "house-bim-reconciled-native-lock-edges-delta"
rows = json.loads((stage / "evidence.json").read_text())
assert len(rows) == 2

for row in rows:
    live = (workspace / row["path"]).read_bytes()
    staged = (stage / "objects" / row["after"]).read_bytes()
    assert sha256(live).hexdigest() == row["live"]
    assert sha256(staged).hexdigest() == row["after"]
    edge_line = f' "{row["edge"]}",\n'.encode()
    assert len(staged) == len(live) + len(edge_line)
    live_toml = tomllib.loads(live.decode())
    staged_toml = tomllib.loads(staged.decode())
    assert len(staged_toml["package"]) == row["packages"]
    destination = [package for package in staged_toml["package"] if package["name"] == row["edge"]]
    editor = [package for package in staged_toml["package"] if package["name"] == "semio-s-artifact-bim-model-bim"]
    assert len(destination) == len(editor) == 1
    assert editor[0]["dependencies"].count(row["edge"]) == 1
    editor[0]["dependencies"].remove(row["edge"])
    assert live_toml == staged_toml
    print(row["path"], row["packages"], row["edge"])
