import hashlib
import json
import os
from pathlib import Path
import statistics
import subprocess
import sys
import tempfile
import time

source = Path(sys.argv[1]).resolve()
archive = Path(sys.argv[2]).resolve()
rustc = Path(sys.argv[3]).resolve()
sdk = Path(sys.argv[4]).resolve()
name = "semio_framework_repo_sealed_status"
owner, = archive.glob(name.replace("_", "-") + "/*/out")
baseline = owner / f"lib{name}-{owner.parent.name}.rlib"
closure = dict(json.loads(baseline.with_suffix(".rmeta.semio-deps").read_text())["dependencies"])
linker = rustc.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
args = [str(rustc), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}", "--edition=2024"]
directories = sorted(archive.glob("*/*/out"))
for folder in directories:
    args.extend(("-L", f"dependency={folder}"))
direct = []
for crate in ("serde_json", "semio_framework_hash", "semio_framework_repo_dashboard_fleet"):
    expected = {value for stem, value in closure.items() if stem.rpartition("-")[0] == crate}
    assert len(expected) == 1, (crate, expected)
    selected = {}
    for folder in directories:
        for meta in folder.glob(f"lib{crate}-*.rmeta"):
            sidecar = meta.with_suffix(".rmeta.semio-deps")
            if sidecar.exists() and meta.with_suffix(".rlib").exists() and json.loads(sidecar.read_text())["svh"] in expected:
                stat = meta.stat()
                selected.setdefault((stat.st_dev, stat.st_ino), meta)
    assert len(selected) == 1, (crate, list(selected.values()))
    meta, = selected.values()
    direct.extend((f"--extern={crate}={meta}", f"--extern={crate}={meta.with_suffix('.rlib')}"))

def run(arguments, environment, **options):
    result = subprocess.run(arguments, env=environment, **options)
    if result.returncode:
        sys.exit(result.returncode)
    return result

env = dict(os.environ, SDKROOT=str(sdk))
artifacts = Path(__file__).parent / "🗑️generated"
with tempfile.TemporaryDirectory(prefix="sealed-batch-", dir=artifacts) as tmp:
    scratch = Path(tmp)
    build = [*args, "--crate-name", name, "-Cmetadata=sealed_status_batch", "-Copt-level=3", *direct, str(source / "🦀️.rs")]
    current = scratch / f"lib{name}.rlib"
    run([*build, "--crate-type=rlib", "-o", str(current)], env)
    tests = scratch / "test"
    run([*build, "--test", "-o", str(tests)], env)
    run([str(tests)], dict(env, SEMIO_TEST_ARTIFACT_DIR=tmp))

    runner = scratch / "runner.rs"
    runner.write_text(f"use {name}::state; use std::path::Path; "
                      'fn main(){let root = std::env::args().nth(1).unwrap();'
                      'let result = state(Path::new(&root), &|| false).unwrap();'
                      'println!("{}", result);}')
    old_runner = scratch / "serial"
    new_runner = scratch / "batched"
    run([*args, f"--extern={name}={baseline.with_suffix('.rmeta')}", f"--extern={name}={baseline}",
         str(runner), "-o", str(old_runner)], env)
    run([*args, f"--extern={name}={current}", str(runner), "-o", str(new_runner)], env)

    workspace = scratch / "work"
    policy = json.loads((source.parent / "🔣️.json").read_text())
    store = workspace / policy["cacheDirectory"]
    status_policy = json.loads((source / "🧬️schema/🔣️.json").read_text())["definitions"]["Policy"]["const"]
    tree = {"files": [], "directories": [], "listings": [], "absent": [f"probe-{i:04}" for i in range(4096)]}
    for i in range(9):
        entry = f"receipt-{i}"
        directory = store / hashlib.sha256(entry.encode()).hexdigest()[:16]
        directory.mkdir(parents=True)
        digest = hashlib.sha256((entry + "tree").encode()).hexdigest()
        pointer = {"version":1,"entry":entry,"digest":digest,"loader":"0"*64,"bytes":4096,
                   "files":1,"promotedAtMs":1700000000000+i,"previous":[]}
        (directory / status_policy["pointerFile"]).write_text(json.dumps(pointer))
        (directory / (digest + ".seal.json")).write_text(json.dumps({"digest":digest,"entry":entry,"tree":tree}))
    for leaf in ("probe-0000", "probe-4095"):
        (workspace / leaf).write_text("")
    samples = {"serial": [], "batched": []}
    expected = None
    runners = (("serial", old_runner), ("batched", new_runner))
    for _, runner in runners:
        run([str(runner), str(workspace)], env, stdout=subprocess.DEVNULL)
    for index in range(8):
        for label, runner in (runners if index % 2 == 0 else runners[::-1]):
            start = time.monotonic()
            report = json.loads(run([str(runner), str(workspace)], env, stdout=subprocess.PIPE, text=True).stdout)
            duration = round((time.monotonic() - start) * 1000, 1)
            assert report["drift"] == {"count":2,"examples":["probe-0000","probe-4095"]}, report["drift"]
            expected = report if expected is None else expected
            assert report == expected, label
            samples[label].append(duration)
    print(json.dumps({"receipts":9,"factsPerReceipt":4096,"elapsedMilliseconds":samples,
                      "medianMilliseconds":{key:statistics.median(value) for key,value in samples.items()}}))
