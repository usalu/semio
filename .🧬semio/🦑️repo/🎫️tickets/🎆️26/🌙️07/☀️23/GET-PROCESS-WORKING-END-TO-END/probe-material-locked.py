import argparse
import hashlib
import json
import os
from pathlib import Path
import subprocess


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("output", type=Path)
    parser.add_argument("--lane", choices=("process", "process-extension-robotic", "wood", "metal", "concrete"), default="process")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[7]
    work = args.output.resolve()
    work.mkdir()
    (work / "owner.pid").write_text(f"{os.getpid()}\n")
    if args.lane == "process":
        workspace = root / "🌎️hub"
        component = workspace / "🧩️compositions/🏭️process/🧩️component"
    else:
        names = {"process-extension-robotic": "🤖️robotic", "wood": "🪵️wood", "metal": "🔩️metal", "concrete": "🧱️concrete"}
        workspace = root / "✏️s/🔌️plugins/🏭️process/🧩️extensions" / names[args.lane]
        component = workspace / "🧩️component"
    lock = workspace / "Cargo.lock"
    alternate = work / "Cargo.lock"
    original = lock.read_bytes()
    alternate.write_bytes(original)
    before = hashlib.sha256(original).hexdigest()
    (work / "before.sha256").write_text(before + "\n")
    manifest = component / "📦️packages/🦀️rust/Cargo.toml"
    cargo = Path.home() / ".cargo/bin/cargo"
    environment = os.environ | {"CARGO_RESOLVER_LOCKFILE_PATH": str(alternate), "CARGO_BUILD_RUSTC": "rustc",
                                "CARGO_BUILD_RUSTC_WRAPPER": ""}
    environment.setdefault("SEMIO_SCHEDULER_DIRECTORY", str(work.parent / "browser-publish-scheduler"))
    command = ["repo", "capacity", "run", "--memory=1024", "--cpu=1", "--", str(cargo), "rustc",
               "--manifest-path", str(manifest), "--lib", "-Z", "unstable-options", "--unit-graph", "--locked", "--offline",
               "--target", "wasm32-wasip2", "--profile", "wasm-prototype", "--config", 'profile.wasm-prototype.inherits="dev"',
               "--config", 'profile.wasm-prototype.opt-level="s"', "--config", "profile.wasm-prototype.codegen-units=16",
               "--config", 'profile.wasm-prototype.lto="off"', "--config", "profile.wasm-prototype.incremental=false"]
    graph = work / "graph.json"
    with graph.open("x") as out, (work / "tool.log").open("x") as err:
        code = subprocess.run(command, cwd=root, env=environment, stdout=out, stderr=err).returncode
    units = len(json.loads(graph.read_text())["units"]) if code == 0 else None
    verdict = {"exit": code, "changed": alternate.read_bytes() != original, "units": units,
               "liveLockUnchanged": lock.read_bytes() == original}
    (work / "status").write_text(json.dumps(verdict) + "\n")
    print(verdict, flush=True)
    raise SystemExit(code)


if __name__ == "__main__":
    main()
