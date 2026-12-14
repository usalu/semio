'''🧬 Resolve the two exact PDF candidate workspace locks in the managed overlay.'''
import hashlib
import json
import os
from pathlib import Path
import re
import runpy
import subprocess
import sys

COMPONENT = "semio-hub-stdio-pdf-1-7-editors-component"
COMPONENTS = (
    "semio-hub-stdio-pdf-component",
    "semio-hub-stdio-pdf-1-4-component",
    COMPONENT,
    "semio-hub-stdio-pdf-1-7-viewers-component",
)
DECLARATION = "semio-s-artifact-stdio-pdf-declaration"
AGGREGATE = "semio-s-artifact-stdio-pdf"
HUB = Path("🌎️hub")
PDF = Path("✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf")
OVERLAY = re.compile(r"^\[stage\] overlay (.+) \(\w+\)$")
PACKAGE = re.compile(r"^([a-z0-9._-]+) v[0-9]")


def tree(repo, stage, env, workspace, selected, target):
    '''🌳 Get Cargo's exact dependency closure and its resolved overlay lock.'''
    selection = tuple(arg for package in selected for arg in ("-p", package))
    arguments = (
        str(repo), "stage", "cargo", str(stage), "--store=shared", "--configuration=prototype", "--",
        "tree", "--manifest-path", (workspace / "Cargo.toml").as_posix(), "--offline", *selection,
        "--edges", "normal,build", "--prefix", "none", "--format", "{p}", *target,
    )
    overlay = None
    packages = set()
    with subprocess.Popen(arguments, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True) as process:
        for line in process.stdout:
            line = line.rstrip()
            match = OVERLAY.fullmatch(line)
            if match:
                overlay = Path(match[1]).resolve(strict=True)
            match = PACKAGE.match(line)
            if match:
                packages.add(match[1])
            else:
                print(line, flush=True)
        if process.wait():
            raise subprocess.CalledProcessError(process.returncode, arguments)
    missing = set(selected) - packages
    if overlay is None or overlay == Path.cwd() or missing:
        raise ValueError(f"Missing managed overlay or Cargo packages in {workspace}: {sorted(missing)}")
    lock = (overlay / workspace / "Cargo.lock").resolve(strict=True)
    if not lock.is_relative_to(overlay):
        raise ValueError(f"Cargo lock escaped the staged overlay: {lock}")
    return packages, lock.read_bytes()


def stage_locks(stage, identity, stage_identity, locks):
    '''🛡️ Record only the checked workspace locks against verified live bases.'''
    metadata_path = stage / "stage.json"
    baseline = metadata_path.read_bytes()
    metadata = json.loads(baseline)
    bases = metadata["bases"]
    writes = []
    for path, data in locks.items():
        live = path.read_bytes()
        digest = hashlib.sha256(live).hexdigest()
        key = path.as_posix()
        if key in bases and bases[key] != digest:
            raise ValueError(f"Stale lock preimage: {path}")
        target = stage / "tree" / path
        if data == live and not target.exists():
            continue
        if len(str(target).encode("utf-16-le")) // 2 > 256:
            raise ValueError(f"Staged lock exceeds path budget: {target}")
        bases[key] = digest
        writes.append((path, target, live, stage / "base" / digest, data))
    if stage_identity(stage) != identity or metadata_path.read_bytes() != baseline:
        raise ValueError("The PDF carve changed during lock resolution")
    for path, _, live, blob, _ in writes:
        if path.read_bytes() != live or blob.exists() and blob.read_bytes() != live:
            raise ValueError(f"Lock preimage changed during staging: {path}")
    for path, target, live, blob, data in writes:
        if not blob.exists():
            with blob.open("xb") as file:
                file.write(live)
        target.parent.mkdir(parents=True, exist_ok=True)
        target.write_bytes(data)
        print(f"Recorded managed Cargo lock {path} ({hashlib.sha256(data).hexdigest()})", flush=True)
    if writes:
        metadata_path.write_text(json.dumps(metadata, ensure_ascii=False, indent=1) + "\n")


def main(ticket, stage, probe_run, installation, canonical_groups):
    '''🚦 Ensure the new launcher passed the staged probe before resolving focused locks.'''
    gates = runpy.run_path(str(ticket / "verify-pdf-carve-after-lock.py"))
    stage_identity = runpy.run_path(str(ticket / "pdf-capture-after-native.py"))["stage_identity"]
    gates["wait_for_lock"](probe_run, 2100)
    stage = stage.resolve(strict=True)
    identity = stage_identity(stage)
    active = json.loads((installation / "current.json").read_text())["generation"]
    probe_log = Path(".cache/f/runs") / probe_run / "output.log"
    if f"Probing Cargo with installed repo generation {active}" not in probe_log.read_text():
        raise ValueError("The active launcher differs from the successful Cargo probe")
    repo = installation / "g" / active / ("repo.exe" if os.name == "nt" else "repo")
    env = {**os.environ, "SEMIO_REPO_BINARY": str(repo), "PATH": str(repo.parent) + os.pathsep + os.environ["PATH"]}
    selected = COMPONENTS if canonical_groups else (COMPONENT,)
    names, hub_lock = tree(repo, stage, env, HUB, selected, ("--target", "wasm32-wasip2"))
    if DECLARATION not in names or AGGREGATE in names:
        raise ValueError(f"Wrong PDF editor closure: declaration={DECLARATION in names}, aggregate={AGGREGATE in names}")
    print(f"Verified {len(selected)} Wasm PDF roots with {len(names)} dependency packages and no aggregate PDF crate.", flush=True)
    _, pdf_lock = tree(repo, stage, env, PDF, (DECLARATION,), ())
    stage_locks(stage, identity, stage_identity, {HUB / "Cargo.lock": hub_lock, PDF / "Cargo.lock": pdf_lock})


if __name__ == "__main__":
    if len(sys.argv) not in (5, 6) or len(sys.argv) == 6 and sys.argv[5] != "--canonical-groups":
        raise SystemExit("usage: resolve-pdf-carve-locks.py <ticket> <stage> <probe-id> <installation> [--canonical-groups]")
    main(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3], Path(sys.argv[4]), len(sys.argv) == 6)
