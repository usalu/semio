"""🧿️ Launch a sealed Sourcing dev generation after proving both locked targets."""
import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import tomllib

TICKET = Path(__file__).parent
OUTPUT = TICKET / "🗑️generated"
WORKSPACE = Path.cwd()
LOCK_TARGETS = json.loads((TICKET / "sourcing-lock-targets.json").read_bytes())

def path_prefix(name):
    if not re.fullmatch(r"[a-z0-9-]{1,48}", name):
        raise ValueError("Bounded attempt prefix required")
    return OUTPUT / name

def held_cut(prefix):
    if prefix.with_suffix(".exit").read_text().strip() != "0":
        raise RuntimeError("Successful source capture required")
    return verify_held_cut(json.loads(prefix.with_suffix(".log").read_text().splitlines()[-1]))

def verify_held_cut(cut):
    root = Path(cut["root"])
    if not re.fullmatch(r"[a-f0-9]{64}", cut["digest"]) or root.name != cut["digest"][:12]:
        raise RuntimeError("Exact source cut required")
    image = root / ".snapshot.rows"
    with image.open("rb") as stream:
        if hashlib.file_digest(stream, "sha256").hexdigest() != cut["digest"]:
            raise RuntimeError("Held source inventory differs")
    with image.open(encoding="utf-8") as stream:
        for line in stream:
            if not line.startswith("l\t"):
                continue
            _, member, target = line.rstrip("\n").split("\t", 2)
            if Path(member).name == "node_modules":
                continue
            link = root / member
            if Path(target).is_absolute() or os.readlink(link) != target or not link.resolve(strict=True).is_relative_to(root):
                raise RuntimeError(f"Retained link cannot be used in a private overlay: {member}")
    return cut, root

def lock_target_digests(root):
    return {
        target["target"]: hashlib.sha256((root / target["manifest"]).with_name("Cargo.lock").read_bytes()).hexdigest()
        for target in LOCK_TARGETS
    }

def reuse_locked_targets(root, digest, receipt):
    report = json.loads(receipt.read_bytes())
    targets = report.get("targets")
    if report.get("sourceCutDigest") != digest or not isinstance(targets, list) or len(targets) != len(LOCK_TARGETS):
        raise RuntimeError("Exact retained Cargo preflight receipt required")
    checked = {}
    for target in targets:
        label, packages, checksum = (target.get(key) for key in ("target", "packages", "lockSha256"))
        if label in checked or type(packages) is not int or packages <= 0:
            raise RuntimeError("Complete retained Cargo preflight target required")
        checked[label] = checksum
    if checked != lock_target_digests(root):
        raise RuntimeError("Held locks differ from verified Cargo preflight")
    return targets

def locked_targets(root):
    env = dict(os.environ, RUSTC="rustc", CARGO_BUILD_RUSTC="rustc", RUSTC_WRAPPER="", RUSTC_WORKSPACE_WRAPPER="", CARGO_BUILD_RUSTC_WRAPPER="", CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER="")
    with (root / "rust-toolchain.toml").open("rb") as policy:
        channel = tomllib.load(policy)["toolchain"]["channel"]
    rustup = subprocess.run(["repo", "tools", "exec", "--light", "rustup", "--", "run", channel, "rustc", "-vV"], text=True, capture_output=True, timeout=120)
    native = next((line[6:] for line in rustup.stdout.splitlines() if line.startswith("host: ")), None)
    if native is None:
        raise RuntimeError("Registered native Rust target required")
    results = []
    for target in LOCK_TARGETS:
        label, package = target["target"], target["package"]
        platform = native if target["platform"] == "native" else target["platform"]
        manifest = root / target["manifest"]
        lock = manifest.with_name("Cargo.lock")
        checksum = hashlib.sha256(lock.read_bytes()).hexdigest()
        with tempfile.TemporaryFile(dir=OUTPUT) as result, tempfile.TemporaryFile(dir=OUTPUT) as diagnostic:
            probe = subprocess.run(["repo", "tools", "exec", "--light", "cargo", "--", "metadata", "--locked", "--offline", "--format-version", "1", "--filter-platform", platform, "--manifest-path", str(manifest)], env=env, stdout=result, stderr=diagnostic, timeout=180)
            if probe.returncode:
                raise RuntimeError(f"Locked Cargo resolution refused the {label} target with exit {probe.returncode}")
            result.seek(0)
            rows = json.load(result)["packages"]
        if checksum != hashlib.sha256(lock.read_bytes()).hexdigest() or not any(row["name"] == package for row in rows):
            raise RuntimeError(f"Exact {label} package and lock required")
        results.append({"target": label, "packages": len(rows), "lockSha256": checksum})
    return results

def main(capture, attempt, prior_preflight=None):
    cut, root = held_cut(path_prefix(capture))
    prefix = path_prefix(attempt)
    proof = path_prefix(prior_preflight).with_suffix(".preflight.json") if prior_preflight else None
    targets = reuse_locked_targets(root, cut["digest"], proof) if proof else locked_targets(root)
    with prefix.with_suffix(".preflight.json").open("x") as receipt:
        record = {"sourceCutDigest": cut["digest"], "targets": targets}
        if proof:
            record["reusedPreflight"] = proof.name
        json.dump(record, receipt)
    with prefix.with_suffix(".log").open("xb") as log:
        process = subprocess.Popen(["repo", "tools", "exec", "--light", "python", "--", "-B", str(TICKET / "serve-sourcing-current-broker.py"), str(prefix), "--source-cut="+cut["digest"]], stdin=subprocess.DEVNULL, stdout=log, stderr=subprocess.STDOUT, start_new_session=True)
    with prefix.with_suffix(".pid").open("x") as receipt:
        receipt.write(f"{process.pid}\n")
    print(json.dumps({"wrapper":process.pid,"sourceCutDigest":cut["digest"]}))

if __name__ == "__main__":
    main(*sys.argv[1:])
