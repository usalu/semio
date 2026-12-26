"""📦️ Wait for the repaired guest and package its stripped runtime in a fresh diagnostic stage."""
from hashlib import file_digest
from pathlib import Path
import argparse
import json
import os
import subprocess
import time


def digest(path):
    with path.open("rb") as source:
        return file_digest(source, "sha256").hexdigest()


def wait_for_build(record):
    while True:
        run = json.loads(record.read_text())
        if run.get("exitCode") is not None:
            if run["exitCode"] != 0:
                raise RuntimeError(f"guest build {run['id']} exited {run['exitCode']}")
            return run["startedAtMs"]
        time.sleep(5)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    for argument in ("run", "build", "page", "instance", "stage"):
        parser.add_argument(argument, type=Path)
    parser.add_argument("previous_bytes", type=int)
    args = parser.parse_args()
    production = Path(__file__).resolve().parent
    component = args.build / "t/wasm32-wasip2/release/semio_hub_cad_component.wasm"
    if args.stage.exists():
        raise FileExistsError(args.stage)
    started = wait_for_build(args.run)
    stat = component.stat()
    if stat.st_mtime_ns // 1_000_000 < started or stat.st_size == args.previous_bytes:
        raise RuntimeError("guest build did not replace the previous component")
    print(f"Compiled component SHA-256 {digest(component)} ({stat.st_size} bytes)", flush=True)

    env = os.environ.copy()
    env.pop("SEMIO_HOST_CAPACITY", None)
    env.update(
        ROOT_DIR=str(args.build),
        GUEST_MODE="release",
        SEMIO_LANGUAGE="en",
        SITE_TREE=str(args.page),
        BOOT_INSTANCE=str(args.instance),
        SITE_STAGE=str(args.stage),
        SITE_SESSION=str(args.stage.with_name(args.stage.name + "-session")),
        TARGET=str(args.stage.with_name(args.stage.name + "-unused-publish")),
        SEMIO_NATIVE_TRANSPILE_BIN=str(args.build / "tools/semio-native-transpile"),
    )

    def run(*command):
        subprocess.run(command, env=env, check=True)

    def admitted(memory, *command):
        run("repo", "capacity", "run", f"--memory={memory}", "--cpu=2", "--", *command)

    admitted(2600, "bash", production / "boot-live.sh", "modules", "cad")
    runtime = args.instance / "modules/📐️cad/semio_hub_cad_component.core.wasm"
    named = args.instance / "work/cad/transpiled" / runtime.name
    if digest(named) != digest(runtime):
        raise RuntimeError("materialization changed the named core")
    stripped = runtime.with_suffix(".strip")
    admitted(2200, "repo", "tools", "exec", "python", "--", "-I",
             production / "strip-names.py", named, stripped)
    stripped.replace(runtime)
    print(f"Stripped runtime SHA-256 {digest(runtime)}", flush=True)
    admitted(1500, "bash", production / "boot-live.sh", "catalog")
    run("bash", production / "publish-site.sh", "bundle")
    admitted(2600, "bash", production / "publish-site.sh", "assemble")
    run("repo", "tools", "exec", "--light", "python", "--", "-I",
        production / "check-site.py", args.stage)


if __name__ == "__main__":
    main()
