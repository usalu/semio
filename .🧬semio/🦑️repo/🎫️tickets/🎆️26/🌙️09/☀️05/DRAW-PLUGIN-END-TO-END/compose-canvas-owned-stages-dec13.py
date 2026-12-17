"""🧩 Compose Canvas owner stages only where the declared predecessors still match."""
from hashlib import sha256
from pathlib import Path
from zipfile import ZIP_DEFLATED, ZipFile, ZipInfo
import json
import subprocess
import sys

generated = Path(__file__).parent / "🗑️generated"
source, source_digest, destination, *children = sys.argv[1:]
def digest(data):
    return sha256(data).hexdigest()

def verified_zip(name, checksum):
    file = generated / (name + ".zip")
    assert digest(file.read_bytes()) == checksum, name
    return ZipFile(file)

with verified_zip(source, source_digest) as archive:
    manifest = json.loads(archive.read("stage.json"))
    outputs = {path: archive.read("tree/" + path) for path in manifest["bases"]}
    assert all(digest(data) == manifest["outputs"][path] for path, data in outputs.items())

for name, checksum in zip(children[::2], children[1::2], strict=True):
    with verified_zip(name, checksum) as child:
        index = json.loads(child.read("stage.json"))
        assert index["parent"] == {"name": source + ".zip", "sha256": source_digest}, name
        requires = index.get("requires", [])
        assert isinstance(requires, list), name
        manifest["required"] = list(dict.fromkeys([*manifest["required"], *requires]))
        for path, base in index["bases"].items():
            assert len(path.encode("utf-16-le")) // 2 <= 256, path
            if path in outputs:
                assert manifest["bases"][path] == base, path
                assert digest(outputs[path]) == index["dependencies"][path], path
            else:
                assert path not in index["dependencies"], path
            manifest["bases"][path] = base
            outputs[path] = child.read("tree/" + path)
        manifest["components"][name] = checksum

manifest.update(id=destination, parent=dict(id=source, sha256=source_digest),
                outputs={path: digest(data) for path, data in outputs.items()})
rust = [data.decode() for path, data in outputs.items() if path.endswith(".rs")]
parsed = "\n".join(f"mod source_{k} {{\n{text}\n}}" for k, text in enumerate(rust))
subprocess.run(["repo","tools","exec","--light","rustc","--","--edition=2024","-Zparse-crate-root-only","-"],
               input=parsed,text=True,check=True)
entries = {"stage.json": json.dumps(manifest, ensure_ascii=False, sort_keys=True).encode(),
           **{"tree/" + path: data for path, data in outputs.items()}}
path = generated / (destination + ".zip")
with ZipFile(path, "w") as archive:
    for key, data in sorted(entries.items()):
        archive.writestr(ZipInfo(key), data, compress_type=ZIP_DEFLATED)
with ZipFile(path) as archive:
    assert archive.testzip() is None
    assert all(archive.read(key) == data for key, data in entries.items())
print(json.dumps(dict(sha256=digest(path.read_bytes()), parsed_rust=len(rust), paths=len(outputs))))
