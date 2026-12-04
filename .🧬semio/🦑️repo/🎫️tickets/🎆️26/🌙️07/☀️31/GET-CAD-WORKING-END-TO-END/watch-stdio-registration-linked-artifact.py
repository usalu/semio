"""🔎 Observe only a new registration binary from the still-held Stdio run."""
from datetime import datetime
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import time

OUT = Path(__file__).resolve().parent / "🗑️generated"
SOURCE = OUT / "stdio-registration-unlinked-held-source-1941.json"
BASELINE = OUT / "stdio-registration-artifact-baseline-1943.json"
ARTIFACT = OUT / "stdio-registration-linked-artifact.json"
NAME = re.compile(r"registered_surfaces-[a-f0-9]+(?:\.exe)?")


def digest(path):
    """🔏 Hash artifact bytes without retaining the executable in memory."""
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def stamp(path):
    """📐 Record the physical file identity and modification state."""
    stat = path.stat()
    return (stat.st_dev, stat.st_ino, stat.st_size, stat.st_mtime_ns)


def live_birth(source):
    """🪪 Read the active Cargo birth identity through the original process table."""
    result = subprocess.run(
        ["ps", "-o", "lstart=", "-p", str(source["cargoPid"])],
        capture_output=True, text=True, timeout=5,
    )
    return result.returncode == 0 and result.stdout.strip() == source["cargoBirth"]


def verify_source(source):
    """📸 Require the exact captured source receipt and scoped files."""
    root = Path(source["snapshotRoot"])
    receipt = root.with_name(root.name + ".receipt.json")
    return digest(receipt) == source["receiptSha256"] and all(
        digest(root / name) == expected for name, expected in source["sources"].items()
    )


def new_binaries(source, baseline):
    """🧪 Ignore prior file identities and coalesce the same linked inode."""
    candidates = {}
    for location in source["buildDirectories"].values():
        root = Path(location)
        if str(root) == source["buildDirectories"].get("SEMIO_UNIT_CACHE_ROOT"):
            continue
        for path in root.glob("*/deps/registered_surfaces-*"):
            if not NAME.fullmatch(path.name) or path.is_symlink() or not path.is_file() or not os.access(path, os.X_OK):
                continue
            try:
                identity = stamp(path)
            except FileNotFoundError:
                continue
            if baseline.get(str(path)) == identity[1:]:
                continue
            candidates.setdefault(identity[:2], (path, identity))
    return list(candidates.values())


def capture(source, path, identity):
    """🧾 Check dep-info and keep bytes bound to the held source and live lane."""
    dep = (path.with_suffix(".d") if path.suffix==".exe" else path.with_name(path.name+".d"))
    if not dep.is_file():
        return None
    tests = [name for name in source["sources"] if "registered-surfaces" in name and name.endswith(".rs")]
    if len(tests) != 1 or str(Path(source["snapshotRoot"]) / tests[0]) not in dep.read_text(encoding="utf-8"):
        return None
    dependency_identity = stamp(dep)
    artifact_sha = digest(path)
    dep_sha = digest(dep)
    if stamp(path) != identity or stamp(dep) != dependency_identity or not verify_source(source) or not live_birth(source):
        return None
    return {
        "version": 1, "capturedAt": datetime.now().astimezone().isoformat(timespec="seconds"),
        "cargoPid": source["cargoPid"], "cargoBirth": source["cargoBirth"],
        "snapshot": source["snapshot"], "sourceReceiptSha256": source["receiptSha256"],
        "path": str(path), "sha256": artifact_sha, "identity": list(identity),
        "depInfo": str(dep), "depInfoSha256": dep_sha,
    }


def main():
    source = json.loads(SOURCE.read_bytes())
    baseline = {
        row["path"]: (row["inode"], row["size"], row["mtimeNs"])
        for row in json.loads(BASELINE.read_bytes())["artifacts"]
    }
    if ARTIFACT.exists() or not live_birth(source) or not verify_source(source):
        raise SystemExit("No unique live Stdio source to observe")
    print(f"Watching Stdio Cargo {source['cargoPid']} on {source['snapshot']}", flush=True)
    deadline = time.monotonic() + 21600
    while time.monotonic() < deadline and live_birth(source):
        candidates = new_binaries(source, baseline)
        if len(candidates) > 1:
            raise SystemExit("Multiple new registration artifacts are ambiguous")
        if candidates:
            try:
                observation = capture(source, *candidates[0])
            except FileNotFoundError:
                observation = None
            if observation is not None:
                with ARTIFACT.open("x", encoding="utf-8") as file:
                    json.dump(observation, file, ensure_ascii=False, indent=2)
                    file.write("\n")
                print("Captured live linked artifact observation", flush=True)
                return
        time.sleep(2)
    raise SystemExit("No source-bound linked artifact was observed before retirement or timeout")


if __name__ == "__main__":
    main()
