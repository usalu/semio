"""🧊️ Build and identify a fresh CAD component without the launcher project graph."""

import argparse
import hashlib
import json
from pathlib import Path
import re
import subprocess
import time

TICKET = Path(__file__).resolve().parent
GENERATED = TICKET / "🗑️generated"
ROOT = Path.cwd()
RECEIPT = GENERATED / "cad-obj-frozen-component-receipt.json"
REJECTED = "2216a48900a28e6dbbd515340bc2d52f09aec0db7370d241a6900997363c594a"
COMPONENT_TARGET = "semio_hub_cad_component"
COMPONENT_MANIFEST = Path("🌎️hub/🧩️compositions/📐️cad/🧩️component/📦️packages/🦀️rust/Cargo.toml")



def digest(path):
    with path.open("rb") as source:
        return hashlib.file_digest(source, "sha256").hexdigest()


def read_build(log, expected_manifest=None):
    """🧾️ Requires one exact selected artifact before one successful Cargo terminal."""
    snapshot = None
    artifact = None
    terminal = None
    for line in log:
        source_snapshot = re.search(r"Source snapshot (sha256:[a-f0-9]+): .*This run reads only the snapshot", line)
        if source_snapshot:
            if snapshot is not None:
                raise RuntimeError("The Cargo stream has multiple source snapshots")
            snapshot = source_snapshot.group(1)
        if not line.startswith("{"):
            continue
        try:
            row = json.loads(line)
        except json.JSONDecodeError:
            continue
        if not isinstance(row, dict):
            continue
        reason = row.get("reason")
        if terminal is not None and reason in {"compiler-artifact", "compiler-message", "build-script-executed", "build-finished"}:
            raise RuntimeError("Cargo emitted compiler events after its terminal")
        if reason == "build-finished":
            if artifact is None:
                raise RuntimeError("Cargo finished before the selected artifact")
            terminal = row.get("success") is True
            continue
        target = row.get("target")
        if reason != "compiler-artifact" or not isinstance(target, dict) or target.get("name") != COMPONENT_TARGET:
            continue
        if artifact is not None or not isinstance(target.get("kind"), list) or "cdylib" not in target["kind"]:
            raise RuntimeError("A unique CAD cdylib artifact is required")
        manifest = row.get("manifest_path")
        if not isinstance(manifest, str) or not Path(manifest).is_absolute() or tuple(Path(manifest).parts[-len(COMPONENT_MANIFEST.parts):]) != COMPONENT_MANIFEST.parts:
            raise RuntimeError("The CAD artifact belongs to a different manifest")
        if expected_manifest is not None and Path(manifest).resolve() != expected_manifest.resolve():
            raise RuntimeError("The CAD artifact belongs to a different source snapshot")
        filenames = row.get("filenames")
        if not isinstance(filenames, list):
            raise RuntimeError("The CAD artifact has no declared files")
        candidates = [Path(name) for name in filenames if isinstance(name, str) and Path(name).is_absolute() and Path(name).name == COMPONENT_TARGET + ".wasm"]
        if len(candidates) != 1:
            raise RuntimeError("Exactly one CAD Wasm component is required")
        artifact = candidates[0]
    return snapshot, artifact, terminal is True



def tracked_paths():
    """📌️ Names the corrective CAD and Store sources relative to the workspace."""
    geometry, = (ROOT / "✏️s/🔌️plugins/📐️cad").glob("**/🧬️schema/📐️geometry/🦀️.rs")
    return (geometry.relative_to(ROOT), Path("🧰️framework/🛍️products/💻️os/🔨️modules/🏪️store/📬️paged-one-item/🧬️mutation-apply/🦀️.rs"))


def write_json(path, value):
    """📝️ Writes one new ticket evidence file and refuses to replace prior evidence."""
    with path.open("x", encoding="utf-8") as output:
        json.dump(value, output, ensure_ascii=False, indent=2)
        output.write("\n")


def wait_for_cargo(build_log):
    """⏳️ Reads the owning Cargo process's actual terminal marker."""
    deadline = time.monotonic() + 21600
    while time.monotonic() < deadline:
        with build_log.open("rb") as source:
            source.seek(max(0, build_log.stat().st_size - 65536))
            tail = source.read().decode(encoding="utf-8", errors="replace")
        result = re.search(r"^repo cargo exit (-?\d+)\s*$", tail, re.MULTILINE)
        if result is not None:
            return int(result[1])
        time.sleep(5)
    raise TimeoutError("The existing frozen Cargo run has no terminal marker")


def write_component_receipt(snapshot, artifact, tracked, witness=None):
    """📦️ Binds the exact compiler artifact and corrective input hashes for private use."""
    sha = digest(artifact)
    if sha == REJECTED:
        raise RuntimeError("The component still has the rejected browser artifact identity")
    receipt = {"snapshot": snapshot, "component": str(artifact.resolve()), "sha256": sha,
               "size": artifact.stat().st_size, "trackedSources": {str(path): value for path, value in tracked.items()}}
    if witness is not None:
        receipt["sourceWitness"] = {"file": witness.name, "sha256": digest(witness)}
    write_json(RECEIPT, receipt)
    print("CAD component produced", sha, receipt["size"], RECEIPT, flush=True)


def ensure_frozen_component_receipt(snapshot, artifact, tracked, witness):
    """🔐️ Reuses only an existing receipt that binds the exact recovered artifact and witness."""
    if not RECEIPT.exists():
        write_component_receipt(snapshot, artifact, tracked, witness)
        return
    sha = digest(artifact)
    expected = {"snapshot": snapshot, "component": str(artifact.resolve()), "sha256": sha,
                "size": artifact.stat().st_size, "trackedSources": {str(path): value for path, value in tracked.items()},
                "sourceWitness": {"file": witness.name, "sha256": digest(witness)}}
    if sha == REJECTED or json.loads(RECEIPT.read_text(encoding="utf-8")) != expected:
        raise RuntimeError("The existing component receipt does not match the recovered artifact and source witness")


def recover_frozen_component(build_log, expected_snapshot, frozen_root):
    """🧾️ Attests corrective sources while the original captured checkout is still mounted."""
    paths = tracked_paths()
    snapshot_receipt = frozen_root.with_name(frozen_root.name + ".receipt.json")
    lease_owner = frozen_root.with_name(frozen_root.name + ".lock") / "owner"
    owner = lease_owner.read_text(encoding="utf-8").strip()
    receipt_bytes = snapshot_receipt.read_bytes()
    receipt = json.loads(receipt_bytes)
    full_snapshot = receipt.get("digest", "")
    if (not owner.isdecimal() or receipt.get("consistent") is not True
            or not re.fullmatch(r"sha256:[a-f0-9]{64}", full_snapshot)
            or not full_snapshot.startswith(expected_snapshot)
            or Path(receipt.get("snapshotRoot", "")).resolve() != frozen_root):
        raise RuntimeError("The live snapshot lease has no matching consistent Repo receipt")
    with build_log.open(encoding="utf-8", errors="replace") as log:
        introductory_rows = [log.readline() for _ in range(12)]
    tracking = {}
    for line in introductory_rows:
        match = re.fullmatch(r"Source at invocation ([a-f0-9]{64}) (.+)\n", line)
        if match:
            tracking[Path(match[2])] = match[1]
    snapshot, _, complete = read_build(introductory_rows)
    if snapshot != expected_snapshot or complete or set(tracking) != set(paths):
        raise RuntimeError("The live build header does not bind the requested frozen inputs")
    with build_log.open(encoding="utf-8", errors="replace") as log:
        for line in log:
            if not line.startswith('{"reason":"compiler-artifact"'):
                continue
            row = json.loads(line)
            if Path(row.get("manifest_path", "")).resolve().is_relative_to(frozen_root):
                break
        else:
            raise RuntimeError("The existing Cargo build has no artifact rooted in this mounted checkout")
    if any(digest(frozen_root / path) != wanted for path, wanted in tracking.items()):
        raise RuntimeError("The mounted frozen sources differ from the logged corrective inputs")
    witness = GENERATED / f"{build_log.stem}-source-witness.json"
    if lease_owner.read_text(encoding="utf-8").strip() != owner or snapshot_receipt.read_bytes() != receipt_bytes:
        raise RuntimeError("The snapshot lease or receipt changed during input observation")
    write_json(witness, {"snapshot": snapshot, "fullSnapshot": full_snapshot, "sourceRoot": str(frozen_root),
                         "leaseOwner": int(owner), "snapshotReceiptSha256": hashlib.sha256(receipt_bytes).hexdigest(),
                         "trackedSources": {str(path): sha for path, sha in tracking.items()}})
    print("Attested exact frozen inputs while the Cargo snapshot is mounted", witness, flush=True)
    status = wait_for_cargo(build_log)
    if status:
        return status
    with build_log.open(encoding="utf-8", errors="replace") as log:
        confirmed_snapshot, artifact, completed = read_build(log, frozen_root / COMPONENT_MANIFEST)
    if confirmed_snapshot != snapshot or not completed or artifact is None or not artifact.is_file():
        raise RuntimeError("The matching terminal CAD compiler artifact is missing")
    ensure_frozen_component_receipt(snapshot, artifact, tracking, witness)
    return 0


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--label", help="Separate the log from earlier settled attempts")
    parser.add_argument("--recover-snapshot", type=Path, help="Mount of a known already-running immutable snapshot")
    parser.add_argument("--expected-snapshot", help="Snapshot identity required for recovery")
    args = parser.parse_args()
    if args.label is not None and not re.fullmatch(r"[a-z0-9-]+", args.label):
        parser.error("--label requires lowercase letters, digits or hyphens")
    label = "" if args.label is None else f"-{args.label}"
    build_log = GENERATED / f"cad-obj-frozen-component-build{label}.log"
    if args.recover_snapshot is not None:
        if not re.fullmatch(r"sha256:[a-f0-9]+", args.expected_snapshot or ""):
            parser.error("--recover-snapshot requires --expected-snapshot")
        return recover_frozen_component(build_log, args.expected_snapshot, args.recover_snapshot.resolve(strict=True))
    tracked = {path: digest(ROOT / path) for path in tracked_paths()}
    command = [
        "repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1",
        "--", "build", "--manifest-path", str(ROOT / "🌎️hub/Cargo.toml"),
        "-p", "semio-hub-cad-component", "--lib", "--target", "wasm32-wasip2", "--message-format=json",
    ]
    with build_log.open("x", encoding="utf-8") as log:
        print("Scoped CAD component build", json.dumps(command, ensure_ascii=False), file=log, flush=True)
        for path, sha in tracked.items():
            print("Source at invocation", sha, path, file=log, flush=True)
        result = subprocess.run(command, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT)
        print("repo cargo exit", result.returncode, file=log)
    if result.returncode:
        return result.returncode
    with build_log.open(encoding="utf-8", errors="replace") as log:
        snapshot, artifact, completed = read_build(log)
    if not snapshot or not completed or artifact is None or not artifact.is_file():
        raise RuntimeError("The exact immutable Cargo snapshot and successful component artifact are required")
    if any(digest(ROOT / path) != sha for path, sha in tracked.items()):
        raise RuntimeError("A tracked source changed across the scoped build")
    write_component_receipt(snapshot, artifact, tracked)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
