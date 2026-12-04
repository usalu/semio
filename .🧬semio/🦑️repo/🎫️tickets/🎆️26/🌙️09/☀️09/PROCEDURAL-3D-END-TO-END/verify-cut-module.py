"""🔎️ Compare a published module's source and core receipts with one retained cut."""
import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re


def require(condition, reason):
    if not condition:
        raise ValueError(reason)


def digest_file(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def read_document(directory, name):
    return json.loads((directory / name).read_bytes())


def verify(cut, directory_name, plugin):
    require(re.fullmatch(r"[a-f0-9]{64}", cut), "Expected a full source cut digest")
    key = PurePosixPath(directory_name)
    require(key.name == directory_name and directory_name not in (".", "..")
            and "\\" not in directory_name and ":" not in directory_name,
            "Expected one module directory name")
    snapshot = Path(".cache/s") / cut[:12]
    module = Path(".cache/b/p/m/c") / cut / "browser/prototype/modules" / directory_name
    index_path = snapshot / ".snapshot.rows"
    require(read_document(snapshot, ".snapshot.json")["digest"] == cut
            and digest_file(index_path) == cut, "Source cut index digest differs")

    marker = read_document(module, ".semio-artifact.json")
    files = set()
    for path in module.rglob("*"):
        require(not path.is_symlink(), "Unexpected symlink in module publication")
        if path.is_file():
            files.add(path.relative_to(module).as_posix())
    files.remove(".semio-artifact.json")
    require(marker["owner"].endswith(":browser") and sorted(files) == sorted(marker["files"]),
            "Published module roster differs from its ownership marker")

    receipt_name = "🧾️receipt.json"
    receipt = read_document(module, receipt_name)
    sources = read_document(module, "🧾️sources.json")
    transpile = read_document(module, "🧾️transpile.json")
    require(receipt["pluginId"] == plugin and receipt["profile"] == transpile["profile"] == "prototype"
            and digest_file(module / receipt_name) == transpile["componentReceiptSha256"]
            and receipt["wasmSha256"] == transpile["rawComponentSha256"], "Component receipts differ")

    source_rows = sources["rows"]
    source_names = {row[0] for row in source_rows}
    canonical = sorted(source_rows, key=lambda row: "\0".join(row).encode("utf-8"))
    source_digest = hashlib.sha256(json.dumps(canonical, ensure_ascii=False, separators=(",", ":")).encode()).hexdigest()
    require(source_rows and len(source_names) == len(source_rows)
            and source_digest == sources["sourceTreeDigest"] == receipt["sourceTreeDigest"],
            "Component source rows do not match their receipt")
    indexed = {}
    with index_path.open(encoding="utf-8") as index:
        for line in index:
            kind, path, digest, *_ = line.rstrip("\n").split("\t")
            if kind == "f" and path in source_names:
                indexed[path] = digest
    differences = [path for path, digest in source_rows if indexed.get(path) != digest]
    require(not differences, f"{len(differences)} component source entries differ from the cut")

    base_name = transpile["transpile"]["key"]["tools"]["base"]
    def is_core(name):
        return name.startswith(base_name + ".core") and name.endswith(".wasm")

    core_names = {name for name in files if is_core(name)}
    core_receipts = {row["path"]: row for row in transpile["transpile"]["files"] if is_core(row["path"])}
    for item in transpile["optimized"]:
        if item["core"] in core_receipts:
            core_receipts[item["core"]] = item["observation"]["files"][0]
    require(core_names and core_names == core_receipts.keys(), "Core Wasm roster differs")
    for name, row in core_receipts.items():
        path = module / name
        require(path.stat().st_size == row["bytes"] and digest_file(path) == row["sha256"],
                f"Published core Wasm differs for {name}")

    print(json.dumps({"cut": cut, "plugin": plugin, "sourceRows": len(source_rows),
                      "moduleFiles": len(files), "coreWasmFiles": len(core_names),
                      "sourceTreeDigest": source_digest, "componentWasm": receipt["wasmSha256"]}))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("cut")
    parser.add_argument("directory")
    parser.add_argument("plugin")
    args = parser.parse_args()
    verify(args.cut, args.directory, args.plugin)
