"""🔎 Verify supplied held WFC receipt and activation evidence without changing it."""
import hashlib
import io
import json
import os
import re
import stat
import sys
from pathlib import Path

def require(ok, message):
    if not ok:
        raise ValueError(message)

def signature(snapshot):
    return (snapshot.st_dev, snapshot.st_ino, snapshot.st_size, snapshot.st_mtime_ns, snapshot.st_ctime_ns)

def observe(path, collector=None, framed=None, name=None):
    p = Path(path)
    before = p.lstat()
    require(stat.S_ISREG(before.st_mode), f"not a regular file: {p}")
    hashed = hashlib.sha256()
    count = 0
    with p.open("rb") as source:
        require(signature(before) == signature(os.fstat(source.fileno())), f"file changed at open: {p}")
        if framed is not None:
            framed.update((json.dumps([name, before.st_size], ensure_ascii=False, separators=(",", ":")) + "\n").encode())
        while chunk := source.read(1024 * 1024):
            count += len(chunk)
            hashed.update(chunk)
            if framed is not None:
                framed.update(chunk)
            if collector is not None:
                collector.write(chunk)
        require(count == before.st_size and signature(before) == signature(os.fstat(source.fileno())), f"file changed while reading: {p}")
    require(signature(before) == signature(p.lstat()), f"file changed after reading: {p}")
    return count, hashed.hexdigest()

def digest(data):
    return hashlib.sha256(data).hexdigest()

def document(path):
    data = io.BytesIO()
    _, sha256 = observe(path, collector=data)
    return json.loads(data.getvalue()), sha256

def files(root):
    root = Path(root)
    require(root.is_dir() and not root.is_symlink(), f"invalid directory: {root}")
    result = {}
    for folder, dirs, names in os.walk(root, followlinks=False):
        for name in dirs:
            require(not (Path(folder) / name).is_symlink(), "symlink directory")
        for name in names:
            p = Path(folder) / name
            relative = p.relative_to(root).as_posix()
            require(relative not in result, "duplicate path")
            result[relative] = p
    return result

def framed(rows):
    h = hashlib.sha256()
    ordered = sorted(rows, key=lambda name: name.encode("utf-16-be"))
    observations = {name: observe(rows[name], framed=h, name=name) for name in ordered}
    return h.hexdigest(), observations

require(len(sys.argv) == 2, "usage: python verify-wfc-activation.py INPUT.json")
cfg, _ = document(sys.argv[1])
cut = cfg["expectedCut"]
variant = cfg["expectedVariant"]
require(re.fullmatch(r"[0-9a-f]{64}", cut) is not None, "full expected cut required")
require(variant in ("bitmap", "grid2d", "wfc2d", "grid3d", "wfc3d"), "unknown variant")
completion, _ = document(cfg["completion"])
browser, browser_hash = document(cfg["browserReceipt"])
activation, _ = document(cfg["activation"])
require(completion["sourceCutDigest"] == cut and completion["plugin"] == "wfc" and completion["profile"] == "prototype", "completion identity")
require(browser["identity"]["sourceCutDigest"] == cut and browser["identity"]["plugin"] == "wfc" and browser["identity"]["profile"] == "prototype", "browser identity")
require(completion["browserReceiptSha256"] == browser_hash, "browser receipt hash")
require(activation["schema"] == "semio.dev.activation/v1" and activation["variant"] == variant and activation["profile"] == "prototype", "activation identity")
module_digest, module = framed(files(cfg["moduleDirectory"]))
manifest_name = ".semio-artifact.json"
require(manifest_name in module, "artifact manifest required")
manifest, _ = document(Path(cfg["moduleDirectory"]) / manifest_name)
roster = {row["path"]: row for row in browser["files"]}
require(set(manifest) == {"version", "owner", "files"} and manifest["version"] == 1, "artifact manifest schema")
require(manifest["owner"] == browser["identity"]["owner"] and isinstance(manifest["files"], list) and len(set(manifest["files"])) == len(manifest["files"]), "artifact manifest identity")
require(len(roster) == len(browser["files"]) and set(roster) == set(module) - {manifest_name} == set(manifest["files"]), "browser roster")
for name, observation in ((name, module[name]) for name in roster):
    require(observation == (roster[name]["bytes"], roster[name]["sha256"]), f"browser file mismatch: {name}")
support = {}
for row in cfg["support"]:
    name = row["name"]
    require(name and name not in support and not name.startswith("/") and ".." not in name.split("/") and "\\" not in name, "invalid support name")
    support[name] = row["path"]
require(set(cfg["expectedSupportNames"]) == set(support) and len(cfg["expectedSupportNames"]) == len(support) and support, "support roster")
support_digest, _ = framed(support)
artifact = digest((support_digest + module_digest).encode())
wfc = [row for row in activation["plugins"] if row["pluginId"] == "wfc"]
require(len(wfc) == 1 and wfc[0]["artifactSha256"] == artifact, "activation artifact")
members = completion.get("members")
singleton = members is None
if singleton:
    module_path = Path(cfg["moduleDirectory"]).resolve()
    require(Path(cfg["browserReceipt"]).resolve() == module_path.parent / ".r" / module_path.name / "receipt.json" and Path(cfg["completion"]).resolve() == module_path.parent / ".c" / module_path.name / "completion.json", "singleton receipt paths")
    require(completion["package"] == "semio-hub-wfc-component" and len(cfg["members"]) == 1 and cfg["members"][0]["package"] == completion["package"], "singleton package")
    require(completion["cratePath"] == cfg["expectedCratePath"] and re.fullmatch(r"[0-9a-f]{24}", completion["modelGeneration"]) is not None, "singleton completion identity")
    require(browser["identity"]["package"] == completion["package"] and browser["identity"]["owner"] == completion["cratePath"] + "/Cargo.toml:browser", "singleton browser owner")
    members = [{"package": completion["package"]}]
else:
    require(isinstance(members, list) and members and len(members) == len(cfg["members"]), "factory roster required")
    require([row["package"] for row in members] == [row["package"] for row in cfg["members"]], "factory order")
for declared, selected in zip(members, cfg["members"]):
    component, component_hash = document(selected["componentReceipt"])
    transpile, transpile_hash = document(selected["transpileReceipt"])
    raw_bytes, raw_digest = observe(selected["rawWasm"])
    if singleton:
        require(module["🧾️receipt.json"][1] == component_hash and module["🧾️sources.json"][1] == observe(selected["sources"])[1], "singleton model evidence")
        require(browser["identity"]["sourceTreeDigest"] == component["sourceTreeDigest"] and browser["identity"]["provenanceSha256"] == component["provenanceSha256"], "singleton browser provenance")
        sources, _ = document(selected["sources"])
        require(sources["sourceTreeDigest"] == component["sourceTreeDigest"], "singleton source tree")
    else:
        require(component_hash == declared["componentReceiptSha256"] and transpile_hash == declared["transpileReceiptSha256"], "member receipt hashes")
    require(component["pluginId"] == "wfc" and component["profile"] == "prototype" and component["target"] == "wasm32-wasip2", "component identity")
    require(component["wasmSha256"] == raw_digest and component["wasmBytes"] == raw_bytes and transpile["rawComponentSha256"] == raw_digest, "raw component binding")
    require(transpile["componentReceiptSha256"] == component_hash and transpile["profile"] == "prototype", "transpile binding")
    base = transpile["transpile"]["key"]["tools"]["base"]
    require(base == declared["package"].replace("-", "_"), "factory base")
    cores = [row for row in transpile["transpile"]["files"] if row["path"].startswith(base + ".core") and row["path"].endswith(".wasm")]
    require(cores, "missing cores")
    optimized = {row["core"]: row["observation"]["files"][0] for row in transpile["optimized"]}
    actual = {name for name in module if name.startswith(base + ".core") and name.endswith(".wasm")}
    require(actual == {row["path"] for row in cores}, "core roster")
    for row in cores:
        expected = optimized.get(row["path"], row)
        require(module[row["path"]] == (expected["bytes"], expected["sha256"]), "core mismatch")
print(json.dumps({"cut":cut,"variant":variant,"moduleDigest":module_digest,"supportDigest":support_digest,"activationDigest":artifact,"browserReceiptSha256":browser_hash,"members":len(members)}))
