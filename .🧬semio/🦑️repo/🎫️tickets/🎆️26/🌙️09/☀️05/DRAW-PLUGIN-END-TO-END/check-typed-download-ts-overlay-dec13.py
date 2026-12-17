"""🧪 Compare real TypeScript diagnostics for staged transport against the coordinator basis."""
import json
from collections import Counter
from hashlib import sha256
from pathlib import Path
import subprocess
import sys
from tempfile import TemporaryDirectory
from zipfile import ZipFile

ticket = Path(__file__).parent.resolve()
generated = ticket / "🗑️generated"
name, digest = sys.argv[1:]
assert Path(name).name == name
path = generated / name
assert sha256(path.read_bytes()).hexdigest() == digest
base_name = "wgpu-mounted-draw-scene-identity-batched-dec13"
peer_name = name.removesuffix(".zip") + "-peer.zip"
config = "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/⚛️react/📦️packages/🟦️typescript/tsconfig.json"
with ZipFile(path) as archive, ZipFile(generated / (base_name + ".zip")) as base, ZipFile(generated / peer_name) as peer:
    old = json.loads(base.read("stage.json"))
    manifest = json.loads(archive.read("stage.json"))
    scope = ["🧱️elements/🔌️PluginRuntime", "🧱️elements/🏛️ShellHost/⚡️host-effects", "/🧱️elements/📤️SegmentedDownload",
             "/🎠️kernel/⚡️effect", "/🎭️actor/", "/🌐️browser-bundle/", "/🏪️store/👷️worker/", "/🛫️spawned-session/🟢️request-service-operation/", "/🏛️ShellHost/🧵️backbone-worker/", "/🛰️backbone/"]
    roots = [path for path, digest in manifest["outputs"].items()
             if path.endswith((".ts", ".tsx")) and not any(marker in path for marker in (".test.", "🧪️tests", "📜️script"))
             and old["outputs"].get(path) != digest and any(marker in path for marker in scope)]
    before = {}
    after = {}
    for part in manifest["outputs"]:
        if not part.endswith((".ts", ".tsx", "package.json")):
            continue
        base_hash = manifest["bases"][part]
        if base_hash is not None:
            payload = peer.read("peer/" + base_hash)
            assert sha256(payload).hexdigest() == base_hash
            before[part] = payload.decode()
        payload = archive.read("tree/" + part)
        assert sha256(payload).hexdigest() == manifest["outputs"][part]
        after[part] = payload.decode()
    assert roots

context = sorted({path.split("/🧷️actor-reservation/", 1)[0] + "/🧷️actor-reservation/🟦️.ts" for path in roots if "/🧷️actor-reservation/" in path})
assert all(Path(path).is_file() for path in context), context

def check(overlay, paths):
    result = subprocess.run(["repo", "tools", "exec", "--light", "bun", "--",
                             str(ticket / "check-typed-download-ts-overlay-dec13.mjs")],
                            input=json.dumps({"config": config, "overlay": overlay, "roots": paths, "context": context}, ensure_ascii=False),
                            text=True, capture_output=True, check=True)
    parsed = json.loads(result.stdout)
    print(f"{parsed['targetCount']} target files, {parsed['fileCount']} files resolved, {len(parsed['diagnostics'])} diagnostics")
    return parsed["diagnostics"]

baseline = check(before, [path for path in roots if path in before])
candidate = check(after, roots)
def identity(value):
    return value.get("file"), value["code"], value["message"]

known = Counter(identity(value) for value in baseline)
for value in baseline:
    print("baseline", json.dumps(value, ensure_ascii=False))
new = []
for value in candidate:
    key = identity(value)
    if known[key] > 0:
        known[key] -= 1
    else:
        new.append(value)
for value in new:
    print(json.dumps(value, ensure_ascii=False))
if new:
    sys.exit(1)
