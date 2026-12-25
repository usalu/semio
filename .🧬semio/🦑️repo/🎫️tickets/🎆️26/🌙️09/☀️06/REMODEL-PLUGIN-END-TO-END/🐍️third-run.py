"""🏃️ Runs the third turn's laws outside the build lock and deletes each test program after its run. Usage (repo root): python3 -I <this file> <stage folder>"""
import importlib.util
import json
import os
import pathlib
import subprocess
import sys
import time

here = pathlib.Path(__file__).resolve().parent
spec = importlib.util.spec_from_file_location("run_test_binaries", here / "🐍️run-test-binaries.py")
shared = importlib.util.module_from_spec(spec)
spec.loader.exec_module(shared)
stage = pathlib.Path(sys.argv[1])
plans = [
    ("semio_plugin_tests_11_2", ["a_large_document_with_history", "--test-threads=1"], 600),
    ("editor", ["a_finished_reconstruction_drops", "an_aborted_reconstruction_keeps", "a_faulted_reconstruction_keeps", "--test-threads=3"], 900),
]
rows, originals = {}, {}
for name in ("framework", "editor"):
    folder = stage / name
    if not (folder / "tests.json").is_file():
        continue
    for row in json.loads((folder / "tests.json").read_text()):
        rows[row["name"]] = row
    for line in (folder / "build.json").read_text(errors="replace").splitlines():
        message = json.loads(line) if line.startswith("{") else {}
        if message.get("reason") == "compiler-artifact" and message.get("executable") and message["profile"]["test"]:
            originals[message["target"]["name"]] = pathlib.Path(message["executable"])
failed = []
for name, arguments, limit in plans:
    if name not in rows:
        print(f"not built: {name}", flush=True)
        failed.append(name)
        continue
    row = rows[name]
    environment = {**os.environ, **shared.cargo_environment(), "CARGO_MANIFEST_DIR": row["cwd"], "PATH": os.pathsep.join(filter(None, [shared.bun_folder(), os.environ["PATH"]]))}
    print(f"     Running {name} at {time.strftime('%T')}", flush=True)
    try:
        if subprocess.run([row["binary"], *arguments, "--nocapture"], cwd=row["cwd"], env=environment, timeout=limit).returncode:
            failed.append(name)
    except subprocess.TimeoutExpired:
        print(f"{name}: stopped after {limit} s", flush=True)
        failed.append(name)
    print(f"     Finished {name} at {time.strftime('%T')}", flush=True)
for name, row in rows.items():
    for file in (pathlib.Path(row["binary"]), originals.get(name)):
        if file is not None and file.is_file():
            file.unlink()
print(f"failed: {', '.join(failed) or 'none'}", flush=True)
sys.exit(101 if failed else 0)
