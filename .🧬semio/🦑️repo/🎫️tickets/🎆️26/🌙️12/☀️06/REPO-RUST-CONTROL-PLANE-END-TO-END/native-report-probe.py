"""Compile the native reporter against exact managed release libraries."""
from argparse import ArgumentParser
import os
from pathlib import Path
from queue import Queue
import subprocess
import tempfile
from threading import Thread

parser = ArgumentParser()
parser.add_argument("release", type=Path)
parser.add_argument("rustc", type=Path)
parser.add_argument("sdk", type=Path)
parser.add_argument("--filter")
parser.add_argument("--schema", action="store_true")
parser.add_argument("--external-lock", action="store_true")
config, linker = parser.parse_known_args()
release = config.release.resolve(strict=True)
source = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/📊️reporting/🦀️.rs")
names = ("semio_framework_io_ordered_json", "semio_framework_process_machine_state", "semio_framework_physical_lock", "serde_json")
with tempfile.TemporaryDirectory(dir=Path(__file__).parent / "🗑️generated", prefix="native-report-") as directory:
    work = Path(directory)
    for artifact in release.glob("*/*/out/*"):
        if artifact.suffix in {".rlib", ".rmeta", ".dylib", ".so", ".dll"}:
            link = work / artifact.name
            if not link.exists():
                link.symlink_to(artifact)
    def externs(selected):
        external = []
        for name in selected:
            package = name.replace("_", "-") if name.startswith("semio_") else name
            candidates = [
                path for path in (release / package).glob(f"*/out/lib{name}-*.rmeta")
                if path.name.endswith(f"-{path.parents[1].name}.rmeta") and path.with_suffix(".rlib").is_file()
            ]
            metadata = max(candidates, key=lambda path: path.stat().st_mtime_ns)
            for artifact in (metadata, metadata.with_suffix(".rlib")):
                external.extend(("--extern", f"{name}={artifact}"))
        return external

    binary = work / "tests"
    env = dict(os.environ, SDKROOT=str(config.sdk), TMPDIR=directory, TEMP=directory, TMP=directory)
    compiler = [config.rustc, "--edition=2021", "-L", f"dependency={work}"]
    if config.schema:
        reporter = work / "libsemio_framework_repo_build_reporting.rlib"
        subprocess.run([*compiler, "--crate-name", "semio_framework_repo_build_reporting", "--crate-type=rlib",
                        *externs(names[:-1]), source, "-o", reporter], env=env, check=True)
        source = source.parents[2] / "🎛️commands/🧬️schema/🦀️.rs"
        env["CARGO_MANIFEST_DIR"] = str((source.parent / "📦️packages/🦀️rust").resolve())
        names = (
            "semio_framework_repo_command_context", "semio_framework_repo_schema_catalog",
            "semio_framework_repo_schema_twins", "semio_framework_repo_schema_parsers",
            "semio_framework_repo_workspace", "semio_framework_repo_discovery",
            "semio_framework_io_ordered_json", "semio_framework_process_owned_child", "serde_json",
        )
        dependency = ["--extern", f"semio_framework_repo_build_reporting={reporter}"]
    else:
        dependency = []
    subprocess.run([*compiler, "--test", "--crate-name", "native_report_probe", *linker,
                    *externs(names), *dependency, source, "-o", binary], env=env, check=True)
    subprocess.run([binary, "--nocapture", *([config.filter] if config.filter else [])], env=env, check=True)

    if config.external_lock:
        root = work / "external"
        store = root / ".cache/b/o/m"
        reports = store / "reports"
        reports.mkdir(parents=True)
        (reports / "active.json~0123abcd").write_text("script-writer")
        script = Path(__file__).with_name("native-report-lock-holder.ts")
        ready = Queue()
        with subprocess.Popen(["repo", "tools", "exec", "--light", "bun", "--", script, store / "reports.lock"],
                              stdin=subprocess.PIPE, stdout=subprocess.PIPE) as holder:
            Thread(target=lambda: ready.put(holder.stdout.readline()), daemon=True).start()
            try:
                assert ready.get(timeout=20).strip() == b"script-report-writer-ready"
                env["SEMIO_REPORT_TEST_EXTERNAL_LOCK_ROOT"] = str(root)
                subprocess.run([binary, "external_report_writer_excludes_native_publication", "--ignored", "--nocapture"],
                               env=env, check=True)
            finally:
                holder.communicate(b"release\n", timeout=15)
            assert holder.returncode == 0
