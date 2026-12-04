"""📦️ Materializes lockfile-verified TypeScript and schema test packages on an isolated test volume."""
import base64
import concurrent.futures
import hashlib
import io
import json
from pathlib import Path
import os
import shutil
import sys
import tarfile
import tempfile
import urllib.request

ticket = Path(__file__).resolve().parent
checkout = next(path for path in ticket.parents if (path/"Cargo.toml").is_file())
volume = Path(sys.argv[1])
selection = sys.argv[2:]
lock = (Path(selection[0]) if selection else checkout/"bun.lock").read_bytes()
packages = json.loads(lock)["packages"]
wanted = sorted(set(selection[1:])) if selection else ["typescript","@types/bun","@types/node","ajv","ajv-formats"]
if not wanted:
    raise ValueError("A dependency selection is required with an explicit lockfile")
identity = hashlib.sha256(lock)
if selection:
    identity.update(b"\0mode-aware\0" + json.dumps(wanted).encode("utf-8"))
output = volume / ("test-deps-"+identity.hexdigest()[:10])
def install(key):
    coordinate, _, metadata, integrity = packages[key]
    name, version = coordinate.rsplit("@",1)
    if not integrity.startswith("sha512-"): raise ValueError(coordinate)
    url = f"https://registry.npmjs.org/{name}/-/{name.split('/')[-1]}-{version}.tgz"
    with urllib.request.urlopen(url,timeout=12) as response:
        blob = response.read(48*1024*1024+1)
    if len(blob)>48*1024*1024 or hashlib.sha512(blob).digest()!=base64.b64decode(integrity[7:]): raise ValueError(coordinate)
    target=staging/"node_modules"
    remaining=key
    while remaining:
        package, *tail = remaining.split("/",1)
        if package.startswith("@"):
            component,*tail=tail[0].split("/",1)
            package+="/"+component
        target=target/package
        remaining=tail[0] if tail else ""
        if remaining: target=target/"node_modules"
    with tarfile.open(fileobj=io.BytesIO(blob),mode="r:gz") as archive:
        total=0
        prefix=None
        for member in archive:
            parts=Path(member.name).parts
            if len(parts)<2:continue
            if prefix is None:prefix=parts[0]
            if parts[0]!=prefix or any(part in ("..",".","/") or chr(92) in part or ":" in part for part in parts):raise ValueError(member.name)
            path=target.joinpath(*parts[1:])
            if member.isdir():continue
            total+=member.size
            if not member.isfile() or total>140*1024*1024:raise ValueError(member.name)
            path.parent.mkdir(parents=True,exist_ok=True)
            with archive.extractfile(member) as source,path.open("wb") as file:shutil.copyfileobj(source,file)
            path.chmod(0o755 if member.mode & 0o111 else 0o644)
    if json.loads((target/"package.json").read_bytes())["version"]!=version:raise ValueError(coordinate)
    return coordinate

selected=set()
def select(key):
    if key in selected:return
    selected.add(key)
    for dependency in packages[key][2].get("dependencies",{}):
        prefix=key
        while prefix and prefix+"/"+dependency not in packages:
            prefix=prefix.rsplit("/",1)[0] if "/" in prefix else ""
        select(prefix+"/"+dependency if prefix else dependency)
for key in wanted:select(key)
if not output.exists():
    with tempfile.TemporaryDirectory(prefix="package-test-",dir=volume) as scratch:
        staging=Path(scratch)/"tree";staging.mkdir()
        with concurrent.futures.ThreadPoolExecutor(max_workers=4) as pool:
            receipts=list(pool.map(install,sorted(selected)))
        (staging/"receipt.json").write_text(json.dumps({key:packages[key][-1] for key in sorted(selected)},indent=2))
        staging.rename(output)
print(output,sorted(selected))
