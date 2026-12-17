import json
import os
from pathlib import Path
import re
import subprocess
import sys
import tempfile
import time

command = Path(sys.argv[1]).resolve()
archive = Path(sys.argv[2]).resolve()
rustc = Path(sys.argv[3]).resolve()
sdk = Path(sys.argv[4]).resolve()
scratch_root = Path(__file__).parent / "🗑️generated"
name = "semio_framework_repo_capacity_command"
owner, = archive.glob(name.replace("_", "-") + "/*/out")
closure = dict(json.loads((owner / f"lib{name}-{owner.parent.name}.rmeta.semio-deps").read_text())["dependencies"])
manifest = command / "📦️packages/🦀️rust/Cargo.toml"
deps = re.findall(r"^([a-z0-9_-]+)\s*=", manifest.read_text().split("[dependencies]\n", 1)[1], re.M)
directories = sorted(archive.glob("*/*/out"))
linker = rustc.parent.parent / "lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
args = [str(rustc), "-Zunstable-options", "-Clinker-flavor=darwin-lld", f"-Clinker={linker}"]
for path in directories:
    args.extend(("-L", f"dependency={path}"))
direct = []
for dependency in deps:
    alias = dependency.replace("-", "_")
    crate = "semio_framework_process_machine_state" if alias == "machine_state" else alias
    matching = {value for stem, value in closure.items() if stem.rpartition("-")[0] == crate}
    if len(matching) != 1:
        raise RuntimeError(f"No unique archived identity for {crate}: {matching}")
    selected = {}
    for folder in directories:
        for meta in folder.glob(f"lib{crate}-*.rmeta"):
            sidecar = meta.with_suffix(".rmeta.semio-deps")
            if not sidecar.is_file() or not meta.with_suffix(".rlib").is_file():
                continue
            if json.loads(sidecar.read_text())["svh"] in matching:
                stat = meta.stat()
                selected.setdefault((stat.st_dev, stat.st_ino), meta)
    if len(selected) != 1:
        raise RuntimeError(f"No unique retained compiler artifact for {crate}: {list(selected.values())}")
    path, = selected.values()
    direct.extend((f"--extern={alias}={path}", f"--extern={alias}={path.with_suffix('.rlib')}"))
environment = dict(os.environ, SDKROOT=str(sdk), CARGO_MANIFEST_DIR=str(manifest.parent),
                   CARGO_PKG_NAME=name.replace("_", "-"))
def run(arguments, env=environment):
    result = subprocess.run(arguments, env=env)
    if result.returncode:
        sys.exit(result.returncode)

with tempfile.TemporaryDirectory(prefix="capacity-native-", dir=scratch_root) as tmp:
    scratch = Path(tmp)
    source = command / "🦀️.rs"
    library = scratch / f"lib{name}.rlib"
    build = [*args, "--edition=2024", "--crate-name", name, "-Cmetadata=capacity_status_arguments", *direct, str(source)]
    run([*build, "--crate-type=rlib", "-o", str(library)])
    tests = scratch / "test"
    run([*build, "--test", "-o", str(tests)])
    run([str(tests), "authority_tests::native_status_keeps_the_registered_semio_tool_prefix", "--exact"], dict(environment, SEMIO_TEST_ARTIFACT_DIR=tmp))
    driver = scratch / "driver.rs"
    driver.write_text("fn main(){let args:Vec<_>=std::env::args().skip(1).collect();"
                      f"std::process::exit({name}::try_run(&args).unwrap_or(77));}}")
    handler = scratch / "status"
    run([*args, "--edition=2024", str(driver), f"--extern={name}={library}", "-o", str(handler)])
    for args_to_check in (["capacity", "status"], ["--tool=semio", "capacity", "status"], ["--tool", "semio", "capacity", "status"]):
        start = time.monotonic()
        result = subprocess.run([str(handler), *args_to_check, "--json", "--language=en"],
                                env=environment, capture_output=True, text=True)
        if result.returncode != 0:
            print(json.dumps({"arguments":args_to_check, "status":result.returncode}), flush=True)
            sys.exit(result.returncode)
        status = json.loads(result.stdout)
        assert {"host","evaluation","grants","waiters"} <= status.keys()
        print(json.dumps({"arguments":args_to_check, "elapsedMilliseconds":round((time.monotonic()-start)*1000),
                          "reportKeys":sorted(status)}), flush=True)
