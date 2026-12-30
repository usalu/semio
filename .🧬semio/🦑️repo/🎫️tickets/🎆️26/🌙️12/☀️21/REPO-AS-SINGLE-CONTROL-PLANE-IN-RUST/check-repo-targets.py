#!/usr/bin/env python3
"""🧭️ Type-checks the `repo` binary for the installed Linux and Windows targets, offline, one target after another.

usage: python3 -I check-repo-targets.py [--scan] [--jobs=2] [target...]

--scan compiles nothing: it reads `cargo metadata` and runs check-repo-platforms.py.
Without it `cargo check --keep-going` runs in one temporary target folder, which is removed afterwards.
No cross C compiler is installed, so CC and AR of a target that has none are stubs: C sources are NOT compiled or
checked, only the Rust around them. SEMIO_CHECK_C_STUB=off switches the stubs off.
CARGO_HOME must hold the locked crates. Exit code 0 only if every target checks.
"""
import os, pathlib, re, shutil, subprocess, sys, tempfile

TARGETS = ("x86_64-unknown-linux-gnu", "aarch64-unknown-linux-musl", "x86_64-pc-windows-gnu")
REFERENCE = "aarch64-apple-darwin"
CROSS = {"x86_64-unknown-linux-gnu": "x86_64-linux-gnu", "aarch64-unknown-linux-musl": "aarch64-linux-musl", "x86_64-pc-windows-gnu": "x86_64-w64-mingw32"}
FREE_FLOOR = 6 << 30
STUB = """#!/bin/sh
# Creates the file a C compiler or archiver was asked for, empty.
previous=
for argument in "$@"; do
  case $previous in -o) : > "$argument" ;; esac
  case $argument in *.a|*.lib) : > "$argument" ;; -Fo*) : > "${argument#-Fo}" ;; esac
  previous=$argument
done
"""

ticket = pathlib.Path(__file__).resolve().parent
root = next(parent for parent in ticket.parents if (parent / "rust-toolchain.toml").is_file())
channel = re.search(r'(?m)^channel = "([^"]+)"', (root / "rust-toolchain.toml").read_text(encoding="utf-8")).group(1)

def tool(name):
    return subprocess.check_output(["rustup", "which", "--toolchain", channel, name], text=True).strip()

cargo, rustc = tool("cargo"), tool("rustc")
logs = ticket / "🗑️generated" / "repo-targets"
logs.mkdir(parents=True, exist_ok=True)
options = [argument for argument in sys.argv[1:] if argument.startswith("--")]
targets = [argument for argument in sys.argv[1:] if not argument.startswith("--")] or list(TARGETS)
jobs = next((option.split("=", 1)[1] for option in options if option.startswith("--jobs=")), "2")
environment = dict(os.environ, RUSTC=rustc, RUSTC_WRAPPER="", CARGO_INCREMENTAL="0", CARGO_PROFILE_DEV_DEBUG="0",
                   PATH=os.path.dirname(cargo) + os.pathsep + os.environ["PATH"])
work = pathlib.Path(tempfile.mkdtemp(prefix="repo-targets-"))
failed = []
try:
    if "--scan" in options:
        written = []
        for target in [*targets, REFERENCE]:
            written.append(logs / f"metadata-{target}.json")
            with written[-1].open("wb") as output:
                subprocess.run([cargo, "metadata", "--offline", "--locked", "--format-version", "1", "--filter-platform", target], cwd=root, env=environment, stdout=output, check=True)
        subprocess.run([sys.executable, "-I", str(ticket / "check-repo-platforms.py"), *map(str, written)], env=dict(environment, SEMIO_ROOT=str(root)), check=True)
    else:
        stub = work / "stub-cc"
        stub.write_text(STUB, encoding="utf-8")
        stub.chmod(0o755)
        for target in targets:
            free = shutil.disk_usage(work).free
            if free < FREE_FLOOR:
                sys.exit(f"stopped before {target}: {free >> 30} GiB free, {FREE_FLOOR >> 30} GiB needed")
            own = dict(environment, CARGO_TARGET_DIR=str(work / "t"), CARGO_BUILD_BUILD_DIR=str(work / "b"))
            key = target.replace("-", "_")
            stubbed = os.name == "posix" and own.get("SEMIO_CHECK_C_STUB") != "off" and not shutil.which(CROSS.get(target, "") + "-gcc")
            if stubbed:
                own.update({f"CC_{key}": str(stub), f"AR_{key}": str(stub)})
            log = logs / f"{target}.log"
            print(f"== {target}{' (C sources stubbed)' if stubbed else ''}: {log}", flush=True)
            with log.open("wb") as output:
                code = subprocess.run([cargo, "check", "--offline", "--locked", "--keep-going", "--message-format", "short", "-j", jobs,
                                       "-p", "semio-framework-repo-cli", "--bin", "repo", "--target", target], cwd=root, env=own, stdout=output, stderr=subprocess.STDOUT).returncode
            errors = [line for line in log.read_text(encoding="utf-8", errors="replace").splitlines() if re.search(r"(^error|: error)", line)]
            print(f"   exit {code}, {len(errors)} error lines", *errors[:40], sep="\n   ", flush=True)
            if code:
                failed.append(target)
            shutil.rmtree(work / "t" / target, ignore_errors=True)
            shutil.rmtree(work / "b" / target, ignore_errors=True)
finally:
    shutil.rmtree(work, ignore_errors=True)
sys.exit(1 if failed else 0)
