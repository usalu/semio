import hashlib
import io
import json
from pathlib import Path
import tarfile


TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
WORKSPACE = TICKET.parents[6]
BASE = GENERATED / "cb"
OUTPUT = GENERATED / "gc"
FIELDS = (
    ("reserved-store-read-loan", "reserved-tool-job.rs"),
    ("reserved-store-read-loan", "plugin-facade.rs"),
    ("reserved-seqlock-check", "read-facade.rs"),
    ("reserved-seqlock-check", "reserved-work.rs"),
    ("reserved-seqlock-check", "epoch-check.rs"),
    ("reserved-acquire-seqlock", "reserved-preparation.rs"),
    ("reserved-acquire-seqlock", "request-builder.rs"),
)


def digest(data):
    return hashlib.sha256(data).hexdigest()


def read_optional(path):
    try:
        return path.read_bytes()
    except FileNotFoundError:
        return None


def require_hash(data, checksum, label):
    actual = digest(data) if data is not None else None
    if actual != checksum:
        raise ValueError(f"{label} changed: expected {checksum}, observed {actual}")


def main():
    source_manifest = (BASE / "manifest.json").read_bytes()
    require_hash(source_manifest, "d0382fc6bc6da0d11bef8c74cc40b8c67990d98d2123ee634a2d1056e49d75b4", "FE source manifest")
    base = json.loads(source_manifest)
    overlay = Path(base["fe_root"])
    inherited = {entry["path"] for entry in base["entries"]}
    declarations = {
        group: json.loads((GENERATED / group / "paths.json").read_bytes())
        for group, _ in FIELDS
    }
    blobs = {}
    entries = []
    observed = {}
    for group, name in FIELDS:
        rule = declarations[group][name]
        path = rule.get("live") or rule["new_path"]
        old_hash = rule.get("preimage_sha256")
        new_hash = rule["stage_sha256"]
        if name == "epoch-check.rs":
            successor = declarations["reserved-acquire-seqlock"]["epoch-check"]
            if Path(successor["stage"]).name != name or Path(successor["stage"]).parent.name != group:
                raise ValueError("epoch successor points to different source")
            new_hash = successor["stage_sha256"]
        if path in inherited or path in observed:
            raise ValueError(f"duplicate publication path {path}")
        if len(str(WORKSPACE / path).encode("utf-16-le")) // 2 > 256:
            raise ValueError(f"overlong publication path {path}")
        original = WORKSPACE / path
        predecessor = overlay / path
        candidate = GENERATED / group / name
        before = read_optional(predecessor)
        after = candidate.read_bytes()
        require_hash(read_optional(original), old_hash, str(original))
        require_hash(before, old_hash, str(predecessor))
        require_hash(after, new_hash, str(candidate))
        for checksum, data in ((old_hash, before), (new_hash, after)):
            if data is not None:
                blobs[checksum] = data
        observed[path] = (candidate, old_hash, new_hash)
        entries.append({"path": path, "before": old_hash, "after": new_hash})
    for path, (candidate, old_hash, new_hash) in observed.items():
        require_hash(read_optional(WORKSPACE / path), old_hash, path)
        require_hash(read_optional(overlay / path), old_hash, path)
        require_hash(candidate.read_bytes(), new_hash, str(candidate))

    archive = io.BytesIO()
    with tarfile.open(fileobj=archive, mode="w", format=tarfile.USTAR_FORMAT) as writer:
        for checksum, content in sorted(blobs.items()):
            member = tarfile.TarInfo(checksum)
            member.size = len(content)
            member.mode = 0o644
            writer.addfile(member, io.BytesIO(content))
    result = archive.getvalue()
    with tarfile.open(fileobj=io.BytesIO(result), mode="r:") as reader:
        if reader.getnames() != sorted(blobs):
            raise ValueError("archive membership changed")
        for member in reader:
            content = reader.extractfile(member)
            require_hash(content.read(), member.name, member.name)

    manifest = {
        "version": 1,
        "kind": "guarded-original-read-source-cut",
        "base_manifest_sha256": digest(source_manifest),
        "bundle_sha256": digest(result),
        "entries": sorted(entries, key=lambda entry: entry["path"]),
    }
    OUTPUT.mkdir(exist_ok=True)
    for name, payload in (
        ("source.tar", result),
        ("source.json", (json.dumps(manifest, ensure_ascii=False, indent=2) + "\n").encode()),
    ):
        output = OUTPUT / name
        existing = read_optional(output)
        if existing is None:
            with output.open("xb") as file:
                file.write(payload)
        elif existing != payload:
            raise ValueError(f"existing output disagrees: {output}")
        print(f"{digest(payload)}  {output.name}")


if __name__ == "__main__":
    main()
