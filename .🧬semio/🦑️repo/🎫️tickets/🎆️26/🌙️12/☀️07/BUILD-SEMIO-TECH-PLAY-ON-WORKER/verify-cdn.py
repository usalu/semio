"""🔎 Verify an exported Play CDN against its cohort with Python's SHA-256."""

import argparse
import hashlib
import json
from pathlib import Path, PurePosixPath
import re


def require(condition, message):
    if not condition:
        raise ValueError(message)


def digest(path):
    value = hashlib.sha256()
    with path.open("rb") as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b""):
            value.update(chunk)
    return value.hexdigest()


def verify(root, expected_cohort_sha256=None):
    cohort_path = root / "🔣️cohort.json"
    cohort = json.loads(cohort_path.read_bytes())
    cdn = json.loads((root / "🔣️cdn.json").read_bytes())
    require(cohort["mode"] == cdn["mode"] == "release", "Expected a release export")
    cohort_sha256 = digest(cohort_path)
    require(cdn["cohortSha256"] == cohort_sha256, "CDN cohort digest differs")
    published = {entry["family"]: entry for entry in cdn["families"]}
    expected = {"play", "map", "media", "modules"}
    require(set(published) == expected and len(cdn["families"]) == len(expected), "Unexpected CDN families")
    require({entry["family"] for entry in cohort["pages"]} == expected and len(cohort["pages"]) == len(expected), "Unexpected cohort families")
    totals = {}
    for member in cohort["pages"]:
        family = member["family"]
        directory = root / family
        manifest_path = directory / "🧾️page.json"
        require(not directory.is_symlink() and not manifest_path.is_symlink(), f"Unexpected link in {family}")
        require(digest(manifest_path) == member["manifestSha256"], f"Manifest digest differs for {family}")
        manifest = json.loads(manifest_path.read_bytes())
        require(manifest["mode"] == "release" and manifest["family"] == family, f"Wrong manifest for {family}")
        inventory = {manifest_path.name}
        byte_count = manifest_path.stat().st_size
        for file in manifest["files"]:
            name = file["path"]
            relative = PurePosixPath(name)
            require(relative.parts and relative.as_posix() == name and not relative.is_absolute() and ".." not in relative.parts and "\\" not in name and ":" not in name and name not in inventory, f"Unexpected path {family}/{name}")
            path = directory.joinpath(*relative.parts)
            require(path.resolve() == path and path.is_file(), f"Invalid file {family}/{name}")
            require(path.stat().st_size == file["bytes"] and digest(path) == file["sha256"], f"File differs from manifest: {family}/{name}")
            byte_count += file["bytes"]
            inventory.add(name)
        observed = {path.relative_to(directory).as_posix() for path in directory.rglob("*") if path.is_file() or path.is_symlink()}
        require(observed == inventory, f"Export file inventory differs for {family}")
        metadata = published[family]
        require((metadata["directory"], metadata["files"], metadata["bytes"]) == (family, len(inventory), byte_count), f"CDN totals differ for {family}")
        totals[family] = {"files": len(inventory), "bytes": byte_count}
    if expected_cohort_sha256 is not None:
        require(re.fullmatch(r"[0-9a-f]{64}", expected_cohort_sha256) is not None, "Expected lowercase cohort SHA-256")
        require(cohort_sha256 == expected_cohort_sha256, "Export cohort differs from expected build cohort")
    return {"cohortSha256": cohort_sha256, "families": totals}


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("root", type=Path)
    parser.add_argument("--expected-cohort-sha256")
    args = parser.parse_args()
    print(json.dumps(verify(args.root.resolve(), args.expected_cohort_sha256), indent=2))
