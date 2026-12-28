"""📄️ Recovers the exact missing Stdio owner output agreed by two replica peers."""
import base64
from concurrent.futures import ThreadPoolExecutor
import hashlib
import json
from pathlib import Path
import subprocess
import tomllib

root = Path("🌎️hub/🧩️compositions/🗄️stdio/🧩️extensions/📄️documents")
suffixes = (
    "🦀️.rs",
    "📦️packages/🦀️rust/Cargo.toml",
    "📦️packages/🦀️rust/📋️project.json",
    "📦️packages/🦀️rust/📜️script.ts",
    "🧩️component/🦀️.rs",
    "🧩️component/📦️packages/🦀️rust/Cargo.toml",
)
paths = {str(root / name): name for name in suffixes}

def fetch(origin):
    payload = json.dumps({"paths": sorted(paths)}, ensure_ascii=False)
    result = subprocess.run(["repo", "fleet", "mesh", "call", origin, "read", "--input=" + payload],
                            check=True, capture_output=True, encoding="utf-8", timeout=30)
    response = json.loads(result.stdout[result.stdout.index("{"):])
    assert response["ok"] and response["target"] == origin
    value = response["result"]
    assert not value["rest"] and {row["path"] for row in value["rows"]} == paths.keys()
    files = {}
    for row in value["rows"]:
        data = base64.b64decode(row["base64"], validate=True)
        assert len(data) == row["bytes"] and hashlib.sha256(data).hexdigest() == row["sha256"]
        files[row["path"]] = data
    return files

with ThreadPoolExecutor(max_workers=2) as pool:
    first, second = pool.map(fetch, ("g1-m21", "g1-m16"))
assert first == second, "Replica peers disagree about the missing documents owner"

manifests = {
    name: tomllib.loads(data.decode())["package"]["name"]
    for name, data in first.items() if name.endswith("/Cargo.toml")
}
assert set(manifests.values()) == {"semio-hub-stdio-documents", "semio-hub-stdio-documents-component"}
for name, data in first.items():
    path = Path(name)
    assert not path.is_symlink() and (not path.exists() or path.read_bytes() == data), name
for name in sorted(first, key=lambda name: name.endswith("/Cargo.toml")):
    data = first[name]
    path = Path(name)
    path.parent.mkdir(parents=True, exist_ok=True)
    try:
        with path.open("xb") as file:
            file.write(data)
    except FileExistsError:
        assert not path.is_symlink() and path.read_bytes() == data, name
    print(paths[name], hashlib.sha256(data).hexdigest())
