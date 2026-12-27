import base64
import hashlib
import json
import os
import re
from pathlib import Path

generated = Path(__file__).resolve().parent / "🗑️generated"
workspace = Path.cwd().resolve()
wgpu = Path("🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🎯️targets/🧊️wgpu")
modules = wgpu / "⌨️native-entrypoint/📦️modules"
expected = {
    modules / "📋️contract/🔐️generation-channel.ts": "e316586f341205c5d531f71fdf00c8a86a786f704dc61af9b3eeaa2a403349cc",
    modules / "🧬️schema/📜️generation-offer.json": "32aab1318bcab1c257b53e7463c2054ddedddfb3ef1b9f0a7307cc2406f4f498",
    modules / "🧬️schema/🔣️generation-channel.json": "d462288055b30c26baecf85fdbbdd6fccf814aee789a418de2d35369e495474c",
    modules / "🎫️generation/🧪️tests/🔣️.json": "b5e08adab0192cecbf79cf9e91dc694fb0e75fc822bdf24a3c6bed3aa87a49ce",
    modules / "🎫️generation/🧪️tests/🟦️.test.ts": "16474c8733223b191e116a80b8956d862a683aaf3da0bf46c0064e9aab47d036",
    wgpu / "🏛️host-base/🧬️generation-channel/🦀️.rs": "9b7061bc59aa5cddc26d7966575ab3d3174799a8e3b29b160d16ef32de3ec3c4",
    modules / "🎫️generation/🟦️.ts": "787a9fc201b1670846ff3350b95c40350405bb8226f779926499b24a43c348fd",
}

def digest(data):
    return hashlib.sha256(data).hexdigest()

contents = {}
for name in ("generation-peer-read.json", "generation-peer-companions.json"):
    response = json.loads((generated / name).read_bytes())
    if not response["ok"] or response["verb"] != "read" or response["target"] != "g1-m11":
        raise RuntimeError("Unexpected peer source response")
    for row in response["result"]["rows"]:
        path = Path(row["path"])
        data = base64.b64decode(row["base64"], validate=True)
        if path in contents or len(data) != row["bytes"] or digest(data) != row["sha256"] or digest(data) != expected.get(path):
            raise RuntimeError(f"Unverified or duplicate source: {path}")
        contents[path] = data
if contents.keys() != expected.keys():
    raise RuntimeError("Incomplete source batch")

restored_paths = {workspace / path for path in contents}
for path, data in contents.items():
    destination = workspace / path
    if destination.resolve() != destination or len(str(destination).encode("utf-16-le")) // 2 > 256:
        raise RuntimeError(f"Invalid source destination: {path}")
    if destination.exists() and destination.read_bytes() != data:
        raise RuntimeError(f"Concurrent source differs: {path}")
    source = data.decode()
    if path.suffix == ".json":
        json.loads(source)
    if path.suffix == ".ts":
        for relative in re.findall(r'from ["\'](\.{1,2}/[^"\']+)["\']', source):
            dependency = (destination.parent / relative).resolve()
            if dependency not in restored_paths and not dependency.is_file():
                raise RuntimeError(f"Missing relative dependency of {path}: {relative}")

for index, path in enumerate(expected):
    destination = workspace / path
    destination.parent.mkdir(exist_ok=True, parents=True)
    data = contents[path]
    prepared = generated / f"generation-{index}.part"
    with prepared.open("xb") as file:
        file.write(data)
    try:
        try:
            os.link(prepared, destination)
        except FileExistsError:
            if destination.is_symlink() or destination.read_bytes() != data:
                raise
        print(f"{digest(destination.read_bytes())} {path}")
    finally:
        prepared.unlink()
