"""🔎 Bind the Play build receipt to its current published release cohort."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def tree(directory):
    require(directory.is_dir() and not directory.is_symlink(), "Expected physical artifact directory")
    rows = []
    for path in directory.rglob("*"):
        require(not path.is_symlink(), f"Link in artifact: {path}")
        if path.is_dir():
            continue
        require(path.is_file(), f"Non-file in artifact: {path}")
        name = path.relative_to(directory).as_posix()
        rows.append((name, path.stat().st_size, digest(path)))
    rows.sort(key=lambda row: row[0].encode("utf-8"))
    content = b"".join(f"{name}\n{size}\n{sha}\n".encode("utf-8") for name, size, sha in rows)
    return hashlib.sha256(content).hexdigest(), sum(row[1] for row in rows), len(rows), {row[0] for row in rows}


def verify(workspace, receipt_path, machine_state=None):
    receipt = json.loads(receipt_path.read_bytes())
    require(set(receipt) == {"version", "project", "target", "entries", "links"}, "Invalid receipt shape")
    require(receipt["version"] == 1 and receipt["project"] == "@semio-tech/semio-tech-play" and receipt["target"] == "build", "Wrong build receipt identity")
    entries = receipt["entries"]
    require(isinstance(entries, list) and isinstance(receipt["links"], list), "Invalid receipt entries")
    root = PurePosixPath(".cache/b/p/m/play/release/pages")
    pages = workspace.joinpath(*root.parts) if machine_state is None else machine_state.joinpath(*root.parts[1:])
    wanted = {name: (root / name).as_posix() for name in ("play", "map", "media", "modules", "cohort")}
    selected = {}
    for row in entries:
        require(isinstance(row, dict) and set(row) == {"path", "kind", "bytes", "files", "sha256"}, "Invalid receipt entry")
        for name, path in wanted.items():
            if row["path"] == path:
                require(name not in selected and row["kind"] == "directory", f"Duplicate or invalid {name} entry")
                selected[name] = row
    require(set(selected) == set(wanted), "Receipt does not bind the exact release cohort and families")
    for name, row in selected.items():
        directory = pages / name
        sha, size, files, names = tree(directory)
        require((sha, size, files) == (row["sha256"], row["bytes"], row["files"]), f"Receipt mismatch: {name}")
        require(".semio-artifact.json" in names, f"Artifact marker missing: {name}")
    cohort_file = pages / "cohort" / "🔣️cohort.json"
    cohort = json.loads(cohort_file.read_bytes())
    require(cohort.get("version") == 1 and cohort.get("mode") == "release", "Invalid release cohort")
    members = cohort.get("pages")
    require(isinstance(members, list) and len(members) == 4 and {row.get("family") for row in members} == {"play", "map", "media", "modules"}, "Invalid cohort families")
    for row in members:
        manifest = pages / row["family"] / "🧾️page.json"
        require(digest(manifest) == row.get("manifestSha256"), f"Cohort manifest mismatch: {row['family']}")
    return digest(cohort_file)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("workspace", type=Path)
    parser.add_argument("receipt", type=Path)
    parser.add_argument("--machine-state", type=Path)
    args = parser.parse_args()
    print(verify(args.workspace.resolve(), args.receipt.resolve(), args.machine_state and args.machine_state.resolve()))
