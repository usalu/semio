"""🎚️ Compile the exact ordinary run-record laws with pinned release dependencies."""
from pathlib import Path
import json
import os
import subprocess
import sys
import tempfile
import tomllib

archives = Path(sys.argv[1]).resolve(strict=True)
compiler = Path(sys.argv[2]).resolve(strict=True)
sdk = Path(sys.argv[3]).resolve(strict=True) if len(sys.argv) > 3 else None
process = Path("🧰️framework/🔨️modules/🏃️process").resolve(strict=True)
components = [process / "🪓️termination", process / "🏗️build/📜️run-record"]
generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
outputs = [path for path in sorted(archives.glob("*/*/out")) if path.is_dir()]
archive_paths = {path.name: path for output in outputs
                 for path in output.iterdir() if path.suffix in (".rlib", ".rmeta")}

def rust_name(name):
    return name.replace("-", "_")

def dependency_names(package):
    crate = rust_name(package)
    receipt, = (file for file in (archives / package).glob("*/out/lib*.rmeta.semio-deps")
                if file.name == f"lib{crate}-{file.parent.parent.name}.rmeta.semio-deps")
    return {item.rsplit("-", 1)[0]: item for item, _ in json.loads(receipt.read_text())["dependencies"]}

with tempfile.TemporaryDirectory(prefix="run-capture-", dir=generated) as work:
    scratch = Path(work).resolve()
    exe = scratch / ("law.exe" if os.name == "nt" else "law")
    args_file = scratch / "rustc-args"
    common = [f"-Ldependency={path}" for path in [scratch, *outputs]]
    env = {**os.environ, "SEMIO_TEST_ARTIFACT_DIR": str(scratch), "TMPDIR": str(scratch),
           "TMP": str(scratch), "TEMP": str(scratch)}
    link = []
    if sdk:
        env["SDKROOT"] = str(sdk)
        syslib = Path(subprocess.check_output([compiler, "--print", "target-libdir"], text=True).strip())
        link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(syslib.parent / "bin/rust-lld")]
    rebuilt = {}
    for component in components:
        info = component / "📦️packages/🦀️rust/Cargo.toml"
        manifest = tomllib.loads(info.read_text())
        package = manifest["package"]["name"]
        crate = rust_name(package)
        pinned = dependency_names(package)
        source = (info.parent / manifest["lib"]["path"]).resolve(strict=True)
        args = ["--crate-name", crate, "--edition=2021", str(source), *common]
        for alias, item in manifest["dependencies"].items():
            dependency = rust_name(item.get("package", alias))
            for extension in (".rlib", ".rmeta"):
                archive = rebuilt[dependency].with_suffix(extension) if dependency in rebuilt else archive_paths["lib" + pinned[dependency] + extension]
                args.append(f"--extern={rust_name(alias)}={archive}")
        if component == components[0]:
            args += ["--crate-type=rlib", "--emit=link,metadata", "--out-dir", str(scratch)]
            rebuilt[crate] = scratch / f"lib{crate}.rlib"
        else:
            args += ["--test", "-o", str(exe), *link]
        args_file.write_text("\n".join(args) + "\n", encoding="utf-8")
        env["CARGO_MANIFEST_DIR"] = str(info.parent)
        subprocess.run([compiler, "@" + str(args_file)], check=True, env=env)
    subprocess.run([exe, "--nocapture", "run_capture_observations_follow_the_neutral_vectors",
                    "a_terminal_stream_stays_inherited_and_a_signal_cancels_the_record",
                    "a_failing_child_leaves_a_failed_record_and_its_output_in_the_log",
                    "a_full_run_log_marks_only_the_stream_with_lost_bytes",
                    "preinstalled_child_pipes_keep_their_bytes_and_record_wait_evidence"], check=True, env=env)
