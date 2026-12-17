from pathlib import Path
from hashlib import sha256
from io import BytesIO
import argparse
import json
import os
import re
import tarfile
import tempfile
import tomllib

arguments = argparse.ArgumentParser()
arguments.add_argument("--apply", action="store_true")
arguments.add_argument("--repo-root", nargs="+", choices=("capture-command", "store-wire", "program-exchange", "icon-export"))
options = arguments.parse_args()
root = Path.cwd()
private = Path.home() / ".local/share/semio/source-recovery"
repo_roots = {
    "capture-command": "/🎮️declared-capture-command/",
    "store-wire": "/🎮️one-item/📬️publication/📥️lifted/",
    "program-exchange": "/🧳️wasm-program-exchange/",
    "icon-export": "/🖼️IconRenderHost/🎯️targets/🧊️wgpu/📤️export/",
}
if options.repo_root:
    archive_path = private / "repo-four-workspace-member-custody-2026-12-12-2324.tgz"
    archive_sha = "76c0346c6099b11ba7f9a1be0a6bbdd3ac776c3701bf0bfe8609b1be75368fd0"
    workspace_root = root
else:
    archive_path = private / "framework-five-workspace-member-custody-2026-12-12-2310.tgz"
    archive_sha = "3cfc2457bae9dee1769e7307eb4defa1bbe6ed7b60da070330ddb923cc7a1866"
    workspace_root = root / "🧰️framework"
assert sha256(archive_path.read_bytes()).hexdigest() == archive_sha
store = Path("/Volumes/semio-store/v1")
with tarfile.open(archive_path) as archive:
    evidence = json.load(archive.extractfile("EVIDENCE.json"))
    if options.repo_root:
        selected = [repo_roots[key] for key in options.repo_root]
        templates = [Path(member) for member in evidence["members"] if any(prefix in member for prefix in selected)]
        assert len(templates) == len(set(selected))
    else:
        templates = [Path(member) for member in evidence["members"] if "/🫴️receiving/📥️owned/" not in member]
        assert len(templates) == 4
    prefixes = [str(member).removesuffix("📦️packages/🦀️rust/Cargo.toml") for member in templates]
    assert len(set(prefixes)) == len(templates)
    expected = {
        name.removeprefix("peer/"): digest
        for name, digest in evidence["sha256"].items()
        if name.startswith("peer/") and any(name.removeprefix("peer/").startswith(prefix) for prefix in prefixes)
    }
    data = {}
    expected_local = {}
    for name, digest in expected.items():
        relative = Path(name)
        target = root / relative
        assert target.resolve() == target and target.is_relative_to(root / "🧰️framework")
        assert len(str(target).encode("utf-16-le")) // 2 <= 256
        original = archive.extractfile("peer/" + name).read()
        assert sha256(original).hexdigest() == digest
        assert evidence["destinations"][name]["event"]["sha256"] == digest
        assert evidence["destinations"][name]["event"]["operation"] == "put"
        if options.repo_root and "store-wire" in options.repo_root and name.endswith("/🧵️operation-wire/🧳️receiving/🔢️binary/🦀️.rs") and target.is_file():
            observed = target.read_bytes()
            if observed != original:
                prior = archive.extractfile("live/" + name).read()
                old_import = b"use crate::native_source::{pay,polled};"
                peer_import = b"use semio_os_store_canonical_json::funded_work::{pay,polled};"
                assert prior.count(old_import)==1
                preserved = prior.replace(old_import,peer_import,1)
                assert preserved.replace(b"\r\n",b"\n")==original
                assert observed in (prior,preserved), f"Additional local work at {name}"
                original = preserved
                expected_local[target] = prior
        elif target.exists():
            assert target.is_file()
            observed = target.read_bytes()
            if observed != original:
                assert options.repo_root and any(key in options.repo_root and repo_roots[key] in name for key in ("program-exchange", "icon-export"))
                assert evidence["gaps"].get(name) == "divergent live source"
                prior = archive.extractfile("live/" + name).read()
                assert observed == prior, f"Additional local work at {name}"
                expected_local[target] = prior
        data[target] = original

if options.repo_root and "icon-export" in options.repo_root:
    renderer = root / "🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine"
    scene = renderer / "🧱️elements/🎞️Scenes/🎯️targets/🧊️wgpu/🖼️icon-render"
    host = renderer / "🎯️targets/🧊️wgpu/💠️icon-host/📦️packages/🦀️rust/Cargo.toml"
    extra = (
        (scene / "📐️request/🦀️.rs", None, "f7aa822cdebae35e5d1c60292dc268b74077196bdd7b515e419a31dc2b2522a9"),
        (scene / "🦀️.rs", "a5d83caa3a9c63f571fcd363804f3c4eb26bcc7550d324d62a018d798cf26a46", "3a3da872fd866e56c76ce0ca6b074e64e5a5bdb2ed3c2d828da603815aef049f"),
        (host, "2404594a312266f20686497510ab2a3260a9cfc6afe4b893618b2c1e499b7206", "44be9c85db87bfcbb8027f1841d49811f2356e5a98ed18ca36a2f4ccf1e7ccb8"),
    )
    extra_originals = {}
    extra_paths = {}
    for target, before_sha, peer_sha in extra:
        assert target.resolve()==target and len(str(target).encode("utf-16-le")) // 2 <= 256
        peer = (store/"blobs"/peer_sha[:2]/peer_sha).read_bytes()
        assert sha256(peer).hexdigest()==peer_sha
        original = target.read_bytes() if target.is_file() else None
        assert original is None and before_sha is None or original is not None and sha256(original).hexdigest() in (before_sha,peer_sha)
        if target==host:
            assert original is not None
            declaration=next(line for line in peer.splitlines(keepends=True) if line.startswith(b"semio-renderer-wgpu-icon-export ="))
            anchor=next(line for line in original.splitlines(keepends=True) if line.startswith(b"semio-renderer-wgpu-contracts ="))
            assert original.count(anchor)==1
            candidate=original.replace(anchor,anchor+declaration,1)
            assert tomllib.loads(candidate.decode())["dependencies"]["semio-renderer-wgpu-icon-export"]["path"]
        else:
            candidate=peer
        if original is not None:
            expected_local[target]=original
        data[target]=candidate
        extra_originals[target]=(original,peer)
        extra_paths[str(target.relative_to(root))]=peer_sha
    current_head_path=store/"origins/g1-server/head.json"
    raw_head=current_head_path.read_bytes()
    current_head=json.loads(raw_head)
    def icon_scan(number,start=0,stop=None):
        path=current_head_path.parent/"segments"/f"{number:012d}.jsonl"
        with path.open("rb") as stream:
            stream.seek(start)
            value=stream.read() if stop is None else stream.read(stop-start)
        assert stop is None or len(value)==stop-start
        assert not value or value.endswith(b"\n")
        for line in value.splitlines():
            if not line.strip():
                continue
            row=json.loads(line)
            if isinstance(row,dict) and row.get("path") in extra_paths:
                extra_events[row["path"]]=row
    extra_events={}
    for number in range(current_head["segment"]-10,current_head["segment"]+1):
        icon_scan(number,stop=current_head["bytes"] if number==current_head["segment"] else None)
    for _ in range(8):
        updated=current_head_path.read_bytes()
        if updated==raw_head:
            break
        newest=json.loads(updated)
        assert newest["segment"]>=current_head["segment"]
        for number in range(current_head["segment"],newest["segment"]+1):
            icon_scan(number,current_head["bytes"] if number==current_head["segment"] else 0,newest["bytes"] if number==newest["segment"] else None)
        raw_head,current_head=updated,newest
    else:
        raise RuntimeError("Coordinator head continually advanced during icon scope scan")
    assert set(extra_events)==set(extra_paths)
    assert all(row["operation"]=="put" and row["sha256"]==extra_paths[path] for path,row in extra_events.items())

def file_exists(path):
    return path in data or path.is_file()

for relative in templates:
    target = root / relative
    manifest = tomllib.loads(data[target].decode())
    workspace = (target.parent / manifest["package"]["workspace"]).resolve()
    assert workspace == workspace_root, str(workspace)
    library = (target.parent / manifest["lib"]["path"]).resolve()
    assert file_exists(library), str(library)
    sections = [manifest]
    sections.extend(manifest.get("target", {}).values())
    for section in sections:
        for table in ("dependencies", "dev-dependencies", "build-dependencies"):
            for name, spec in section.get(table, {}).items():
                if isinstance(spec, dict) and "path" in spec:
                    dependency = (target.parent / spec["path"] / "Cargo.toml").resolve()
                    assert file_exists(dependency), f"Missing {name} dependency: {dependency}"
                    dependency_source = data[dependency] if dependency in data else dependency.read_bytes()
                    assert tomllib.loads(dependency_source.decode())["package"]["name"] == spec.get("package", name)
    print("Validated", manifest["package"]["name"], relative)
for origin_path, original_head in evidence["heads"].items():
    origin = store / "origins" / origin_path
    head_file = origin / "head.json"
    head_bytes = head_file.read_bytes()
    if sha256(head_bytes).hexdigest() == original_head:
        continue
    head = json.loads(head_bytes)
    boundary = min(evidence["destinations"][name]["event"]["hlc"] for name in expected)
    def verify_segment(content):
        for line in content.splitlines():
            if not line.strip():
                continue
            event = json.loads(line)
            if not isinstance(event, dict):
                continue
            name = event.get("path", "")
            if not any(name.startswith(prefix) for prefix in prefixes) or event.get("hlc", "") < boundary:
                continue
            recorded = evidence["destinations"].get(name, {}).get("event")
            assert recorded is not None, f"New peer event: {name}"
            assert event["hlc"] <= recorded["hlc"], f"Peer path advanced: {name}"
            if event["hlc"] == recorded["hlc"]:
                assert event.get("sha256") == recorded.get("sha256") and event["operation"] == recorded["operation"], f"Changed peer event: {name}"
    for segment in sorted((origin / "segments").glob("*.jsonl"), reverse=True)[:8]:
        if not segment.stem.isdecimal() or int(segment.stem) > head["segment"]:
            continue
        content = segment.read_bytes()
        if int(segment.stem) == head["segment"]:
            assert len(content) >= head["bytes"], f"Incomplete head: {origin_path}"
            content = content[:head["bytes"]]
        verify_segment(content)
    for _ in range(8):
        updated = head_file.read_bytes()
        if updated == head_bytes:
            break
        newest = json.loads(updated)
        assert newest["segment"] >= head["segment"]
        for number in range(head["segment"],newest["segment"]+1):
            segment = origin / "segments" / f"{number:012d}.jsonl"
            start = head["bytes"] if number == head["segment"] else 0
            stop = newest["bytes"] if number == newest["segment"] else None
            assert stop is None or stop >= start
            with segment.open("rb") as stream:
                stream.seek(start)
                content = stream.read() if stop is None else stream.read(stop-start)
            assert stop is None or len(content)==stop-start
            assert not content or content.endswith(b"\n")
            verify_segment(content)
        head_bytes,head=updated,newest
    else:
        raise RuntimeError(f"Peer head continually advanced: {origin_path}")

for target, original in data.items():
    if target.suffix != ".rs":
        continue
    for module in re.findall(r'#\s*\[\s*path\s*=\s*"([^"]+)"\s*\]', original.decode()):
        assert file_exists((target.parent / module).resolve()), f"Missing declared Rust module for {target.relative_to(root)}: {module}"
print("Validated", len(data), "coherent peer files")
if options.apply:
    if options.repo_root and "icon-export" in options.repo_root:
        extra_archive=private/"icon-export-source-split-convergence-2026-12-12-2330.tgz"
        with extra_archive.open("xb") as stream:
            os.fchmod(stream.fileno(),0o600)
            with tarfile.open(fileobj=stream,mode="w:gz") as t:
                for target, versions in extra_originals.items():
                    for variant,body in zip(("live","peer"),versions):
                        if body is None:
                            continue
                        entry=tarfile.TarInfo(variant+"/"+str(target.relative_to(root)))
                        entry.size=len(body)
                        entry.mode=0o600
                        t.addfile(entry,BytesIO(body))
        with tarfile.open(extra_archive,mode="r:gz") as t:
            for target, versions in extra_originals.items():
                for variant,body in zip(("live","peer"),versions):
                    if body is not None:
                        assert t.extractfile(variant+"/"+str(target.relative_to(root))).read()==body
        print("Verified icon split preimages",extra_archive.name,sha256(extra_archive.read_bytes()).hexdigest())
    scratch = Path(__file__).resolve().parent / "🗑️generated"
    scratch.mkdir(exist_ok=True)
    for target, original in sorted(data.items(), key=lambda row: (row[0].name == "Cargo.toml", row[0] in expected_local, str(row[0]))):
        target.parent.mkdir(parents=True, exist_ok=True)
        assert target.resolve() == target
        before = expected_local.get(target)
        with tempfile.NamedTemporaryFile(dir=scratch, delete=False) as staged:
            staged.write(original)
            staged_path = Path(staged.name)
        try:
            staged_path.chmod(0o644)
            if before is None:
                os.link(staged_path, target)
            elif target.read_bytes() != original:
                assert target.read_bytes() == before, f"Additional local work at {target.relative_to(root)}"
                os.replace(staged_path,target)
        except FileExistsError:
            assert target.is_file() and target.read_bytes() == original, f"Peer or local work appeared: {target.relative_to(root)}"
        finally:
            staged_path.unlink(missing_ok=True)
    assert all(target.read_bytes() == body for target, body in data.items())
    print("Exclusive peer materialization verified")
