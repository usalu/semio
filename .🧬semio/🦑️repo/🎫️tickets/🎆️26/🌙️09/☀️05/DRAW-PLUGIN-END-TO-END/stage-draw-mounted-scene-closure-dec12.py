"""🎞️ Assemble the captured mounted projection and all its authored scene files."""

import hashlib
import json
import re
import sys
import tomllib
import zipfile
from pathlib import Path, PurePosixPath


def digest(body):
    return hashlib.sha256(body).hexdigest()


def stage(archive):
    manifest = json.loads(archive.read("stage.json"))
    assert not manifest["deletes"]
    return manifest["bases"], {path: archive.read("tree/" + path) for path in manifest["bases"]}


def captures(archive):
    manifest = json.loads(archive.read("manifest.json"))
    heads = manifest["entries"].copy()
    for change in sorted(manifest["matches"], key=lambda row: row["hlc"]):
        heads[change["path"]] = change
    for i, (path, local) in enumerate(manifest["live"].items()):
        row = heads.get(path)
        if row and row["operation"] != "put":
            raise ValueError(f"Coordinator deleted scoped path {path}")
        peer = row["sha256"] if row else None
        peer_body = archive.read("peer/" + peer) if peer else None
        local_body = archive.read(f"live/{i}") if local else None
        if peer and (digest(peer_body) != peer or len(peer_body) != row["bytes"]):
            raise ValueError(f"Coordinator body differs for {path}")
        if local and digest(local_body) != local:
            raise ValueError(f"Local body differs for {path}")
        yield path, (peer, peer_body, local_body)


def block(source, first, last):
    start = source.index(first, source.index("impl<'a> DocumentVectorJob<'a>"))
    end = source.index(last, start)
    return source[start:end]


def stack_port(local, prior, optimized):
    start = " fn from_source(source:DocumentVectorSource<'a>"
    finish = " /// 🔐️ Owns the genuine immutable store read"
    before = block(prior, start, finish)
    rich = block(local, start, finish)
    assert rich.replace(",suspended_snapshot:None", "") == before
    replacement = block(optimized, start, finish)
    assert replacement.count("preparation:Some(preparation),source,") == 1
    replacement = replacement.replace("preparation:Some(preparation),source,", "preparation:Some(preparation),source,suspended_snapshot:None,")
    local = local.replace(rich, replacement, 1)
    first = " fn step(&mut self,document:&impl DrawingSceneSource"
    last = " pub fn failure_pending("
    before = block(prior, first, last)
    assert block(local, first, last) == before
    replacement = block(optimized, "  #[inline(never)]\n  fn archive_child(", last)
    assert local.count(before) == 1
    return local.replace(before, replacement).encode()


root = Path(sys.argv[1]) / "🗑️generated"
with zipfile.ZipFile(root / "draw-vector-phase-frames-3cde7d2fd0f7.zip") as a:
    original, vector = stage(a)
with zipfile.ZipFile(root / "draw-mounted-projection-coordinator-dec12.zip") as a:
    owner_guard, owner = stage(a)
with zipfile.ZipFile(root / "draw-scene-phase-coordinator-dec12.zip") as a:
    before_guard, before = stage(a)
with zipfile.ZipFile(root / "draw-scene-safe-constructor-coordinator-dec12.zip") as a:
    after_guard, after = stage(a)
assert before_guard == after_guard
with zipfile.ZipFile(root / "draw-mounted-projection-current-dec12.zip") as a:
    mounted = dict(captures(a))
with zipfile.ZipFile(root / "draw-mounted-vector-closure-current-dec12.zip") as a:
    vector_scope = dict(captures(a))

owner_path, = owner
assert digest(owner[owner_path]) == "d4509e0cc149e698f96fced9ead90b83b9ca7b7ae8fd902d3aea7a5521a65ede"
assert owner_guard[owner_path] == mounted[owner_path][0]
prepare_path, = before
assert digest(vector[prepare_path]) == "e70e33c82912c1f115c096db20cc9b2aa8b9a2612d71fa1816605035ab1cbf3e"
assert digest(after[prepare_path]) == "840649d5f2f9c1b8f7acdc9e1a2098712dfc54bac1f757e757d7fdfb69d3811c"
assert before_guard[prepare_path] == vector_scope[prepare_path][0]

files = {**vector, **owner}
files[prepare_path] = stack_port(vector[prepare_path].decode(), before[prepare_path].decode(), after[prepare_path].decode())
bases = {}
for path, (peer, peer_body, local) in {**mounted, **vector_scope}.items():
    if path == owner_path or path == prepare_path:
        bases[path] = peer
    elif path in original:
        original_guard = original[path]
        if original_guard != peer:
            assert peer is None and local and original_guard == digest(local), path
        bases[path] = peer
    elif peer == digest(local):
        continue
    else:
        assert local is not None, path
        bases[path] = peer
        files[path] = local
        if path.endswith("Cargo.toml"):
            old = tomllib.loads(peer_body.decode())
            new = tomllib.loads(local.decode())
            old_deps, new_deps = old.pop("dependencies"), new.pop("dependencies")
            assert old == new and all(new_deps[name] == value for name, value in old_deps.items())
        if "/🧪️tests/" in path:
            peer_tests = set(re.findall(rb"#\[(?:(?:\w+::)*async_)?test(?:[^\]]*)\]\s*(?:async\s+)?fn\s+(\w+)",peer_body))
            local_tests = set(re.findall(rb"#\[(?:(?:\w+::)*async_)?test(?:[^\]]*)\]\s*(?:async\s+)?fn\s+(\w+)",local))
            assert peer_tests and peer_tests <= local_tests
assert set(files) == set(bases)
parent = PurePosixPath(owner_path).parent
frontier, visited = [owner_path], set()
while frontier:
    path = frontier.pop()
    if path in visited:
        continue
    visited.add(path)
    relative = PurePosixPath(path).parent
    for module in re.findall(r'#\[path\s*=\s*"([^"]+)"\]', files[path].decode()):
        resolved = str(relative / module)
        if PurePosixPath(resolved).is_relative_to(parent):
            assert resolved in files, resolved
            frontier.append(resolved)
assert all(path in visited or path.endswith("Cargo.toml") for path in files if PurePosixPath(path).is_relative_to(parent))
manifest = {"version":1,"id":"draw-mounted-scene-closure-dec12","lane":"agent",
            "title":"Compose Draw Mounted Scene and Raster Projection","bases":bases,"deletes":[]}
dest = root / "draw-mounted-scene-closure-dec12.zip"
with zipfile.ZipFile(dest, "x", zipfile.ZIP_DEFLATED) as a:
    for key, body in {"stage.json": json.dumps(manifest, ensure_ascii=False).encode(),
                      **{"tree/" + path: body for path, body in files.items()}}.items():
        a.writestr(zipfile.ZipInfo(key), body, compress_type=zipfile.ZIP_DEFLATED)
print(json.dumps({"paths": len(files), "new": sum(value is None for value in bases.values()),
                  "prepare": digest(files[prepare_path]), "sha256":digest(dest.read_bytes())}))
