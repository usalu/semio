"""🧱️ Checks the engine workspace in dependency order, a few crates per cargo run: check-engine-batches.py LOG_DIRECTORY [--tests] [--size N] [--from N]."""
from pathlib import Path
import argparse
import os
import re
import subprocess

ROOT = next(path for path in Path(__file__).resolve().parents if (path / "AGENTS.md").exists())
MANIFEST = "✏️s/🔌️plugins/🔋️energy/Cargo.toml"


def order():
    base = (ROOT / MANIFEST).parent
    members = re.findall(r'"([^"]+)"', (ROOT / MANIFEST).read_text().split("members = [")[1].split("\n]")[0])
    crates = {}
    for member in members:
        manifest = base.joinpath(member, "Cargo.toml").read_text()
        name = re.search(r'^\s*name\s*=\s*"([^"]+)"', manifest, re.M)[1]
        dependencies, section = set(), ""
        for line in manifest.splitlines():
            line = line.strip()
            if line.startswith("["):
                section = line.strip("[]")
                if ".dependencies." in f".{section}" and not section.startswith("dev-"):
                    dependencies.add(section.rsplit(".", 1)[1])
            elif section.endswith("dependencies") and not section.endswith("dev-dependencies") and re.match(r"[A-Za-z0-9_-]+", line):
                dependencies.add(re.match(r"[A-Za-z0-9_-]+", line)[0])
        crates[name] = dependencies

    ordered = []

    def visit(name):
        if name in ordered:
            return
        for dependency in sorted(crates[name] & crates.keys()):
            visit(dependency)
        ordered.append(name)

    for name in ["model", "schedule", "geometry", "material", "solar", "kernel", "results", "sim"]:
        visit(f"semio-s-plugin-energy-engine-{name}")
    for name in sorted(crates):
        visit(name)
    return ordered


def refresh_lock():
    """🔒️ Refreshes the engine workspace lock offline when a run reports it stale."""
    command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "update", "--workspace", "--offline", "--manifest-path", MANIFEST]
    return subprocess.run(command, cwd=ROOT, env={**os.environ, "SEMIO_LANGUAGE": "en"}).returncode


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("logs", type=Path)
    parser.add_argument("--tests", action="store_true")
    parser.add_argument("--size", type=int, default=5)
    parser.add_argument("--from", dest="first", type=int, default=0)
    parser.add_argument("--first-crates", default="")
    arguments = parser.parse_args()
    arguments.logs.mkdir(parents=True, exist_ok=True)
    crates = order()
    early = [f"semio-s-plugin-energy-engine-{name}" for name in arguments.first_crates.split(",") if name]
    rest = crates[arguments.first :]
    crates = crates[: arguments.first] + [name for name in early if name in rest] + [name for name in rest if name not in early]
    failed = 0
    for start in range(arguments.first, len(crates), arguments.size):
        if (ROOT / ".cache/energy-goal/no-cargo").exists():
            print(f"paused by no-cargo before batch at {start}")
            return 3
        batch = crates[start : start + arguments.size]
        log = arguments.logs / f"{'tests' if arguments.tests else 'lib'}-{start:02}.log"
        command = ["repo", "cargo", "--store=shared", "--configuration=prototype", "--parallelism=1", "--", "check", "--keep-going", "--manifest-path", MANIFEST, "--jobs", "1", "--message-format", "short"]
        command += ["--tests" if arguments.tests else "--lib"] + [word for name in batch for word in ("-p", name)]
        for _ in range(3):
            with log.open("wb") as out:
                code = subprocess.run(command, cwd=ROOT, env={**os.environ, "SEMIO_LANGUAGE": "en"}, stdout=out, stderr=subprocess.STDOUT).returncode
            if not code or "cannot update the lock file" not in log.read_text(errors="replace"):
                break
            refresh_lock()
        short = [name.removeprefix("semio-s-plugin-energy-engine-") for name in batch]
        print(f"batch {start}/{len(crates)} exit {code}: {' '.join(short)}", flush=True)
        if code:
            failed += 1
            errors = sorted({line[:400] for line in log.read_text(errors="replace").splitlines() if re.search(r"(: |^)error(\[E\d+\])?:", line) and "xcrun" not in line and "cache file" not in line})
            print("\n".join(errors[:40]), flush=True)
            return 1
    return failed


if __name__ == "__main__":
    raise SystemExit(main())
