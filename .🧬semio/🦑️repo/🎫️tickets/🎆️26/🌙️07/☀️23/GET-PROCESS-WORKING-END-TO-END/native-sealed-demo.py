#!/usr/bin/env python3
"""🎪️ Build and verify the native Demonstrator descriptor from a held source snapshot."""
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import tempfile

TICKET = Path(__file__).resolve().parent
LIVE = TICKET.parents[6]
GENERATED = TICKET / "🗑️generated"
COMPONENT = Path("🌎️hub/🧩️compositions/🎪️demonstrator/🧩️component")
PACKAGE = Path("📦️packages/🦀️rust")
PAIR = ("🔣️.json", "🛂️.descriptor.semio")


def install(source, destination):
    if destination.is_file() and destination.read_bytes() == source.read_bytes():
        return
    with tempfile.NamedTemporaryFile(dir=destination.parent, prefix=".descriptor-", delete=False) as pending:
        temporary = Path(pending.name)
    try:
        shutil.copy2(source, temporary)
        temporary.replace(destination)
    finally:
        temporary.unlink(missing_ok=True)


def capacity(memory, command, package, environment, log):
    child = "import os,sys; os.chdir(sys.argv[1]); os.execvpe(sys.argv[2], sys.argv[2:], os.environ)"
    args = ["repo", "capacity", "run", f"--memory={memory}", "--cpu=1", "--",
            sys.executable, "-c", child, str(package), *command]
    with log.open("xb") as output:
        return subprocess.run(args, cwd=LIVE, env=environment, stdout=output, stderr=subprocess.STDOUT).returncode


def main(snapshot_tag, run_tag):
    for tag in (snapshot_tag, run_tag):
        if not re.fullmatch(r"[a-z0-9][a-z0-9-]{0,60}", tag):
            raise ValueError(f"invalid tag {tag!r}")
    receipt = json.loads((GENERATED / f"acceptance-source-{snapshot_tag}.json").read_bytes())
    source = Path(receipt["snapshotRoot"]).resolve(strict=True)
    if (receipt["consistent"] is not True or receipt["mode"] != "root"
            or not re.fullmatch(r"sha256:[0-9a-f]{64}", receipt["digest"])
            or str(receipt["holderPid"]) != os.environ.get("SEMIO_ACCEPTANCE_SNAPSHOT_OWNER")
            or Path(receipt["liveRoot"]).resolve() != LIVE
            or source == LIVE
            or not re.fullmatch(rf"process-acceptance-{re.escape(snapshot_tag)}(?:-[0-9]+)?", source.name)):
        raise ValueError("the descriptor source is not the held acceptance snapshot")
    workspace = source / COMPONENT
    if not (workspace / PACKAGE / "Cargo.toml").is_file() or not all((workspace / item).is_file() for item in PAIR):
        raise ValueError("the descriptor fixture is incomplete")
    output = GENERATED / run_tag
    output.mkdir()
    emitted = output / "emit"
    emitted.mkdir()
    cargo_output = output / "emit-demonstrator.txt"
    cache = GENERATED / "native-tests"
    environment = os.environ | {
        "CARGO_BUILD_BUILD_DIR": str(cache / "build"),
        "CARGO_BUILD_RUSTC": "rustc",
        "CARGO_BUILD_RUSTC_WRAPPER": str(TICKET / "native-demo-descriptor-rustc.py"),
        "CARGO_INCREMENTAL": "0",
        "CARGO_PROFILE_DEV_DEBUG": "0",
        "CARGO_PROFILE_DEV_SPLIT_DEBUGINFO": "off",
        "CARGO_TARGET_DIR": str(cache / "target"),
        "CARGO_TERM_COLOR": "never",
        "RUST_MIN_STACK": "67108864",
        "RUST_TEST_THREADS": "1",
        "SEMIO_LANGUAGE": "en",
        "SEMIO_SCHEDULER_DIRECTORY": str(GENERATED / "native-acceptance-scheduler"),
    }
    environment.pop("SEMIO_DESCRIBE_EMIT_DIR", None)
    environment.pop("SEMIO_HOST_CAPACITY", None)
    bun = LIVE / ".cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f"
    environment["PATH"] = os.pathsep.join((str(bun), str(Path.home() / ".bun/bin"), environment.get("PATH", "")))
    print(f"Compiling Demonstrator from {receipt['digest']}", flush=True)
    cargo_status = capacity(
        4096,
        [str(TICKET / "hub-cargo.sh"), "test", "--locked", "-p", "semio-hub-demonstrator-component", "--lib", "descriptor_is_fresh"],
        workspace / PACKAGE,
        environment | {"SEMIO_DESCRIBE_EMIT_DIR": str(emitted)},
        cargo_output,
    )
    builds = re.findall(r"^\s*Running unittests .* \((.*)\)$", cargo_output.read_text(errors="replace"), re.MULTILINE)
    pairs = [p for p in emitted.iterdir() if p.is_dir() and all((p / item).is_file() and (p / item).stat().st_size for item in PAIR)]
    if cargo_status not in (0, 101) or len(builds) != 1 or len(pairs) != 1:
        raise RuntimeError(f"descriptor emission failed with Cargo exit {cargo_status}")
    executable = Path(builds[0]).resolve(strict=True)
    if not executable.is_relative_to(cache) or not executable.is_file():
        raise ValueError("descriptor test executable is outside the ticket cache")
    expected = workspace / PAIR[1]
    backup = output / "expected-before.semio"
    shutil.copy2(expected, backup)
    test_output = output / "verify-demonstrator.txt"
    try:
        install(pairs[0] / PAIR[1], expected)
        status = capacity(1536, [str(executable), "--exact", "descriptor_is_fresh"], workspace / PACKAGE, environment, test_output)
    finally:
        install(backup, expected)
    verification = test_output.read_text(errors="replace")
    if status or "test descriptor_is_fresh ... ok" not in verification or "test result: ok. 1 passed; 0 failed" not in verification:
        raise RuntimeError(f"exact descriptor freshness failed with exit {status}")
    result = {
        "source": receipt["digest"],
        "sourceFiles": receipt["files"],
        "emissionExit": cargo_status,
        "originalExpected": hashlib.sha256(backup.read_bytes()).hexdigest(),
        "verified": {item: hashlib.sha256((pairs[0] / item).read_bytes()).hexdigest() for item in PAIR},
        "pairDirectory": str(pairs[0]),
    }
    (output / "verified.json").write_text(json.dumps(result, indent=2) + "\n")
    print(json.dumps(result))


if __name__ == "__main__":
    main(*sys.argv[1:])
