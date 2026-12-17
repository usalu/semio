import hashlib
import io
import json
from pathlib import Path
import tarfile


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
PRIOR = GENERATED / "gc"
OUTPUT = GENERATED / "pg"
STAGE = GENERATED / "worksheet-preparation-grant"
GUARD_MANIFEST = "d7d50dd99edbab56acf1c0bf105badd9a5fda4a8c5a1d6d9a68c4f43b7e1946d"
NATIVE = {
    "action_packet.rs": (
        "df40716574529e4423b0c20af86e68adb92e7e8db532476db7ff8704747c8ee4",
        "3d33a9907b7211c91dddd7d760c22f4dba4669082ce819b06b99d28376994119",
        "3d33a9907b7211c91dddd7d760c22f4dba4669082ce819b06b99d28376994119",
    ),
    "success.rs": (
        "61580e2789107dfd1852dd785d7aaeb254ae1d78cdcb53273fed806939a9c100",
        "b05be6998a209056ad314c784c692dc01414f5b0ee1240ee945e625a339e63b5",
        "bf02c724e6329ce48fbfa7e8e3624acd19c21595efa46b85908bc2aa9f5e7826",
    ),
}
GUARD_SUCCESSORS = {
    "🪪️epoch/🦀️.rs": (STAGE / "epoch-check.rs", "32892918f69445d7cada3e6fa4db89c93a92c70c1df2cde3da5df1807b3b3458"),
    "🎟️request/🏭️reserved/🦀️.rs": (STAGE / "reserved-work.rs", "480bcad6c3253be0bc8eb380f23856f216715394653041d0822ee3c48ba8962b"),
    "🧵️reserved-tool-job/🦀️.rs": (GENERATED / "guarded-worksheet-child/reserved-tool-job.rs", "dd25acfb04dde576ae44055ee1db9f2a9a4c46b8cca166fdb38e6e41995de48d"),
}


def digest(raw):
    return hashlib.sha256(raw).hexdigest()


def read_checked(path, expected):
    value = path.read_bytes()
    if digest(value) != expected:
        raise ValueError(f"source digest mismatch: {path}")
    return value


def write_once(path, content):
    try:
        with path.open("xb") as file:
            file.write(content)
    except FileExistsError:
        if path.read_bytes() != content:
            raise


def assemble():
    previous = json.loads(read_checked(PRIOR / "source.json", GUARD_MANIFEST))
    fe_manifest = json.loads(read_checked(GENERATED / "cb/manifest.json", previous["base_manifest_sha256"]))
    fe = Path(fe_manifest["fe_root"])
    raw = read_checked(PRIOR / "source.tar", previous["bundle_sha256"])
    blobs = {}
    paths = {}
    inspected_sources = {}
    applied_guards = set()
    with tarfile.open(fileobj=io.BytesIO(raw), mode="r:") as archive:
        for member in archive:
            if not member.isfile() or member.name in blobs:
                raise ValueError("invalid previous archive membership")
            value = archive.extractfile(member).read()
            if digest(value) != member.name:
                raise ValueError("invalid previous archive blob")
            blobs[member.name] = value
    for entry in previous["entries"]:
        path = entry["path"]
        chain = [entry["before"], entry["after"]]
        for suffix, (source, expected) in GUARD_SUCCESSORS.items():
            if path.endswith(suffix):
                if suffix in applied_guards:
                    raise ValueError("duplicate guard successor")
                applied_guards.add(suffix)
                blobs[expected] = read_checked(source, expected)
                inspected_sources[source] = expected
                chain.append(expected)
        paths[path] = chain
    if applied_guards != set(GUARD_SUCCESSORS):
        raise ValueError("missing guard predecessor")
    prior_native = GENERATED / "native-worksheet-handoff"
    for entry in json.loads((prior_native / "sources.json").read_bytes()):
        path = entry["path"]
        name = Path(path).name
        old, middle, new = NATIVE[name]
        if (entry["before"], entry["after"]) != (old, middle) or path in paths:
            raise ValueError("unexpected previous native revisions")
        current = STAGE / name if new != middle else prior_native / name
        for source, expected in ((fe / path, old), (prior_native / name, middle), (current, new)):
            blobs[expected] = read_checked(source, expected)
            inspected_sources[source] = expected
        paths[path] = [old, middle, new] if middle != new else [old, new]
    if len(paths) != 9 or {hash_ for chain in paths.values() for hash_ in chain if hash_} != set(blobs):
        raise ValueError("source-to-blob closure differs")
    for path, expected in inspected_sources.items():
        read_checked(path, expected)

    bundle = io.BytesIO()
    with tarfile.open(fileobj=bundle, mode="w", format=tarfile.USTAR_FORMAT) as archive:
        for checksum, content in sorted(blobs.items()):
            entry = tarfile.TarInfo(checksum)
            entry.mode = 0o644
            entry.size = len(content)
            archive.addfile(entry, io.BytesIO(content))
    raw = bundle.getvalue()
    manifest = {
        "version": 1,
        "kind": "guarded-worksheet-preparation-delta",
        "guard_predecessor_sha256": GUARD_MANIFEST,
        "bundle_sha256": digest(raw),
        "entries": [{"path": path, "revisions": chain} for path, chain in sorted(paths.items())],
    }
    OUTPUT.mkdir(exist_ok=True)
    write_once(OUTPUT / "source.tar", raw)
    content = (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()
    write_once(OUTPUT / "source.json", content)
    print(f"{len(paths)} changed paths, {len(blobs)} exact blobs")
    print(f"{digest(content)}  source.json")
    print(f"{digest(raw)}  source.tar")


if __name__ == "__main__":
    assemble()
