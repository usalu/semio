"""📊 Link current Fleet, metrics and maintained unit tests using the held release libraries."""
from pathlib import Path
import os, subprocess, tomllib
ticket=Path(__file__).resolve().parent
fleet=next(Path.cwd().glob("🧰*/🛍*/🦑*/🔨*/🎛*dashboard/📊*fleet"))
manifest=next(fleet.rglob("Cargo.toml"))
g=ticket/"🗑️generated"
deps=g/"routes/dw/release/deps"
work=g/"routes/metrics-current"
rustc=Path.home()/".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
lld=rustc.parent.parent/"lib/rustlib/aarch64-apple-darwin/bin/rust-lld"
env=dict(os.environ,CARGO_MANIFEST_DIR=str(manifest.parent),CARGO_TARGET_TMPDIR=str(work),SEMIO_TEST_ARTIFACT_DIR=str(work),TMPDIR=str(work),SDKROOT="/Library/Developer/CommandLineTools/SDKs/MacOSX26.sdk")
metrics=next(Path.cwd().glob("🧰*/🔨*/🏃*process/🏗*build/📈*metrics/🦀*.rs"))
lib=work/"libcurrent_metrics.rlib"
subprocess.run([rustc,metrics,"--crate-name","semio_framework_process_metrics","--edition=2021","--crate-type=rlib","-o",lib],env=env,check=True)
args=[rustc,fleet/"🦀️.rs","--crate-name","semio_framework_repo_dashboard_fleet","--edition=2021","--test","-Cdebuginfo=0","-Zunstable-options","-C",f"linker={lld}","-Clinker-flavor=darwin-lld","-Clink-arg=--thinlto-jobs=1","-Clink-arg=--threads=1","-Clink-arg=--lto-O0","-L","dependency="+str(deps),"-o",work/"fleet-tests"]
for name in tomllib.loads(manifest.read_text())["dependencies"]:
    alias=name.replace("-","_")
    if name=="semio-framework-process-metrics": archives=[lib]
    else:
        archive,=deps.glob("lib"+alias+"-*.rlib")
        archives=[archive,archive.with_suffix(".rmeta")]
    for path in archives:
        if path.is_file():args.extend(["--extern",alias+"="+str(path)])
subprocess.run(["/usr/bin/time","-l",*args],env=env,check=True)
subprocess.run([work/"fleet-tests","--test-threads=2"],env=env,check=True)
