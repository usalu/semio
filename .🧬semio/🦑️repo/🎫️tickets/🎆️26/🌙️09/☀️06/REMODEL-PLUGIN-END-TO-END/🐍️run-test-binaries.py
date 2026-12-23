"""🧪️ Runs the test binaries of one ticket build outside the shared build lock. Usage: run-test-binaries.py collect <stage> | run <stage> [libtest args]"""
import glob
import json
import os
import pathlib
import re
import shutil
import subprocess
import sys


def collect(stage):
    rows = []
    for line in (stage / "build.json").read_text(errors="replace").splitlines():
        if not line.startswith("{"):
            continue
        message = json.loads(line)
        if message.get("reason") != "compiler-artifact" or not message.get("executable") or not message["profile"]["test"]:
            continue
        copy = stage / f"{len(rows)}-{pathlib.Path(message['executable']).name}"
        subprocess.run(["cp", "-c", message["executable"], str(copy)], check=True)
        rows.append({"binary": str(copy), "cwd": str(pathlib.Path(message["manifest_path"]).parent), "name": message["target"]["name"]})
    (stage / "tests.json").write_text(json.dumps(rows))
    return 0 if rows else 4


def cargo_environment():
    section = re.search(r"^\[env\]\n(.*?)(?=^\[|\Z)", pathlib.Path(".cargo/config.toml").read_text(), re.M | re.S)
    entries = re.findall(r'^([A-Z_]+)\s*=\s*"([^"]*)"', section[1] if section else "", re.M)
    return {name: value for name, value in entries if name not in os.environ}


def bun_folder():
    runtimes = glob.glob(os.path.expanduser("~/Library/Caches/semio/runtimes/bun/*/bun"))
    return os.path.dirname(max(runtimes, key=os.path.getmtime)) if runtimes else ""


def run(stage, arguments):
    failed = []
    for row in json.loads((stage / "tests.json").read_text()):
        print(f"     Running {row['name']}", flush=True)
        environment = {**os.environ, **cargo_environment(), "CARGO_MANIFEST_DIR": row["cwd"], "PATH": os.pathsep.join(filter(None, [bun_folder(), os.environ["PATH"]]))}
        if subprocess.run([row["binary"], *arguments], cwd=row["cwd"], env=environment).returncode:
            failed.append(row["name"])
    shutil.rmtree(stage)
    print(f"failed test binaries: {', '.join(failed) or 'none'}", flush=True)
    return 101 if failed else 0


if __name__ == "__main__":
    folder = pathlib.Path(sys.argv[2])
    sys.exit(collect(folder) if sys.argv[1] == "collect" else run(folder, sys.argv[3:]))
