import hashlib
import json
import re
import stat
import sys
from pathlib import Path, PurePosixPath


COMPONENTS = {
    "procedural": ("🌀️procedural", "🌎️hub/🧩️compositions/🌀️procedural", "semio-hub-procedural-component"),
    "flow": ("🌊️flow", "🌎️hub/🧩️compositions/🌊️flow", "semio-hub-flow-component"),
    "flow-extension-brep": ("🧊️flow-extension-brep", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/📐️brep", "semio-s-plugin-flow-brep-component"),
    "flow-extension-draw": ("🎨️flow-extension-draw", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw", "semio-s-plugin-flow-draw-component"),
    "flow-extension-math": ("🧮️flow-extension-math", "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🧮️math", "semio-s-plugin-flow-math-component"),
}
CUT = "fcd5b40dd5ba8ba8bd46c08aaef8dde87c05e398c85e227d89dc7d8579961edb"
CHANNEL = 27


def require(condition, message):
    if not condition:
        raise ValueError(message)


def clean_path(value):
    require(isinstance(value, str) and "\\" not in value, f"Invalid path {value!r}")
    path = PurePosixPath(value)
    require(not path.is_absolute() and ".." not in path.parts and path.as_posix() == value, f"Invalid path {value!r}")
    return path


def load_json(path):
    return json.loads(path.read_text(encoding="utf-8"))


def regular_digest(path):
    initial = path.lstat()
    require(stat.S_ISREG(initial.st_mode), f"Unexpected file type {path}")
    with path.open("rb") as stream:
        digest = hashlib.file_digest(stream, "sha256").hexdigest()
    final = path.lstat()
    require((initial.st_ino, initial.st_size, initial.st_mtime_ns) == (final.st_ino, final.st_size, final.st_mtime_ns), f"File changed while verifying {path}")
    return initial.st_size, digest


def source_rows(snapshot, sources, model):
    rows = sources["rows"]
    paths = [row[0] for row in rows]
    require(paths and [path.encode("utf-8") for path in paths] == sorted(set(path.encode("utf-8") for path in paths)), "Invalid component source order or duplicate paths")
    for path in paths:
        clean_path(path)
    encoded = json.dumps(rows, ensure_ascii=False, separators=(",", ":")).encode("utf-8")
    require(hashlib.sha256(encoded).hexdigest() == sources["sourceTreeDigest"] == model["sourceTreeDigest"], "Component source row digest differs")
    wanted = set(paths)
    captured = {}
    with (snapshot / ".snapshot.rows").open(encoding="utf-8") as stream:
        for line in stream:
            kind, path, digest, *_ = line.rstrip("\n").split("\t", 3)
            if kind == "f" and path in wanted:
                require(path not in captured, f"Duplicate snapshot path {path}")
                captured[path] = digest
    differences = [path for path, digest in rows if captured.get(path) != digest]
    require(not differences, f"{len(differences)} source rows differ from fcd. First: {differences[:4]}")
    return len(rows)


def inventory(module, marker, receipt):
    listing = receipt["files"]
    listed = [entry["path"] for entry in listing]
    require(len(listed) == len(set(listed)) and set(listed) == set(marker["files"]), "Browser byte roster differs from owner marker")
    actual = {path.relative_to(module).as_posix() for path in module.rglob("*") if path.is_file() or path.is_symlink()}
    require(actual == set(listed) | {".semio-artifact.json"}, "Physical module roster differs from browser byte receipt")
    total = 0
    for row in listing:
        size, digest = regular_digest(module / clean_path(row["path"]))
        require(size == row["bytes"] and digest == row["sha256"], f"Browser byte identity differs for {row['path']}")
        total += size
    return len(listing), total


def verify(snapshot, module_root, plugin):
    directory, component, package = COMPONENTS[plugin]
    crate = component + "/🧩️component/📦️packages/🦀️rust"
    owner = crate + "/Cargo.toml:browser"
    module = module_root / directory
    receipt_root = module_root / ".r" / directory
    cut = load_json(snapshot / ".snapshot.json")
    require(cut["digest"] == CUT, "Unexpected captured source digest")
    marker = load_json(module / ".semio-artifact.json")
    receipt_marker = load_json(receipt_root / ".semio-artifact.json")
    require(marker["owner"] == owner, "Unexpected module owner")
    require(receipt_marker["owner"] == f"browser-receipt:{crate}" and receipt_marker["files"] == ["receipt.json"], "Unexpected byte receipt owner")
    model = load_json(module / "🧾️receipt.json")
    sources = load_json(module / "🧾️sources.json")
    receipt = load_json(receipt_root / "receipt.json")
    identity = receipt["identity"]
    require(model["pluginId"] == identity["plugin"] == plugin and model["profile"] == identity["profile"] == "prototype", "Unexpected component or build profile")
    require(identity["owner"] == owner and identity["package"] == package, "Unexpected byte receipt identity")
    require(identity["sourceCutDigest"] in (None, CUT), "Browser receipt refers to another source cut")
    require(all(identity[key] == model[key] for key in ("sourceTreeDigest", "provenanceSha256")), "Browser and native receipts differ")
    row_count = source_rows(snapshot, sources, model)
    descriptor = load_json(module / "🔣️.json")
    host = snapshot / "🧰️framework/🔨️modules/🧾️app-channel/🔢️request-sequence/🟦️.ts"
    host_channel = re.search(r"^export const APP_CHANNEL_VERSION = (\d+);", host.read_text(encoding="utf-8"), re.MULTILINE)
    require(host_channel and int(host_channel[1]) == descriptor["executionProtocol"]["appChannelVersion"] == CHANNEL, "Host and component channel differ")
    bridge = (module / "🌉️bridge.js").read_text(encoding="utf-8")
    bridge_channel = re.search(r"^const HOST_CHANNEL = (\d+);", bridge, re.MULTILINE)
    require(bridge_channel, "Bare bridge has no app channel")
    require(regular_digest(module / "🛂️.descriptor.semio")[1] == model["semanticDescriptorSha256"], "Model semantic descriptor digest differs")
    files, size = inventory(module, marker, receipt)
    require(receipt == load_json(receipt_root / "receipt.json"), "Browser publication changed during verification")
    print(json.dumps({"snapshot": CUT, "sourceRows": row_count, "files": files, "bytes": size, "channel": CHANNEL, "bareBridgeChannel": int(bridge_channel[1]), "receipt": identity}))


if __name__ == "__main__":
    for selected_plugin in sys.argv[3:] or ("procedural",):
        verify(Path(sys.argv[1]), Path(sys.argv[2]), selected_plugin)
