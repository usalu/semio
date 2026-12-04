from pathlib import Path
import os, subprocess, sys
root = Path(__file__).parent
out = root / "🗑️generated"
out.mkdir(exist_ok=True)
env = os.environ.copy()
env.update({"CARGO_HOME":"J:/t/codex-fem-camera/cargo","CARGO_BUILD_BUILD_DIR":"G:/t/actor-wire/build","CARGO_TARGET_DIR":"G:/t/actor-wire/target","CARGO_BUILD_RUSTC":"C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe","RUSTC":"C:/Users/Ueli/.rustup/toolchains/nightly-2026-07-20-x86_64-pc-windows-msvc/bin/rustc.exe","CARGO_CACHE_AUTO_CLEAN_FREQUENCY":"never","SEMIO_BUILD_MODE":"prototype","SEMIO_TEST_ARTIFACT_DIR":str(out.resolve()),"TEMP":str(out.resolve()),"TMP":str(out.resolve())})
cases = [("semio-plugin-guest-contract","pending_and_semantic_yield_preserve_actual_core_wire_receipt","actor-pending-current.log")]
failed = False
for package, test, name in cases:
    print(f"Starting {package}::{test}: {name}", flush=True)
    command = ["repo","tools","exec","--light","cargo","--","--config","build.rustc-wrapper=\"\"","test","--offline","--locked","--jobs","1","--manifest-path","C:/semio/Cargo.toml","-p",package,"--lib",test]
    with (out / name).open("w", encoding="utf-8") as log:
        result = subprocess.run(command, env=env, stdout=log, stderr=subprocess.STDOUT)
    print(f"Finished {package}::{test}: exit {result.returncode}", flush=True)
    failed |= result.returncode != 0
sys.exit(int(failed))
