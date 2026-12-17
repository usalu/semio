"""🧪 Run the exact private-overlay Rust law against one shared release lane."""
from pathlib import Path
import os
import re
import subprocess
import sys
import tempfile

modules = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules")
graph = modules / "📚️library/🏗️build/🕸️graph"
source = modules / "⌨️cli/🧭️repo-cli/🏃️script-runtime/native_graph.rs"
marker = "#[cfg(test)]\nmod tests {"
text = marker + source.read_text(encoding="utf-8").split(marker, 1)[1]
fixtures = graph / "🔍️projection/🧪️tests"
for fixture in ("private-task-overlay.json", "task-plan.json"):
    literal = "../../../" + str(fixtures.relative_to(modules) / fixture)
    assert text.count(literal) == 1
    text = text.replace(literal, str((fixtures / fixture).resolve()))
lane = Path(sys.argv[1]).resolve()

def archives(package, crate):
    return sorted((lane / package).glob(f"*/out/lib{crate}-*.rlib"))

def matching_archive(package, crate, symbol):
    return next((p for p in archives(package, crate) if symbol in p.read_bytes() and p.with_suffix(".rmeta").is_file()), None)

reader_name = "semio_framework_repo_library_build_graph"
producer_name = "semio_framework_repo_graph_producer"
reader = matching_archive("semio-framework-repo-library-build-graph", reader_name, b"render_private")
if reader is None:
    raise SystemExit("The matching graph projection archive has not landed")
producer = matching_archive("semio-framework-repo-graph-producer", producer_name, b"task_overlay")
paths = ["-Ldependency=" + str(p) for p in sorted(lane.glob("*/*/out")) if p.is_dir()]
base = ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc"]

def serde_dependencies(archive):
    result = subprocess.run(base + ["-Zls=root", str(archive.with_suffix(".rmeta"))], capture_output=True, text=True, check=True)
    names = re.findall(r"^\d+ (serde_json-[a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE)
    return set(names)

def externs(crate, path):
    return [f"--extern={crate}={artifact}" for artifact in (path, path.with_suffix(".rmeta")) if artifact.is_file()]

def run_rustc(flags, scratch, source_input=None):
    response = Path(scratch) / "rustc-args"
    response.write_text("\n".join(flags + paths) + "\n", encoding="utf-8")
    return subprocess.run(base + ["@" + str(response)], input=source_input, capture_output=True, text=True,
        env={**os.environ, "CARGO_PKG_VERSION": "0.1.0", "TMPDIR": scratch, "TMP": scratch, "TEMP": scratch})

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="overlay-", dir=generated) as scratch:
        exe = Path(scratch) / ("probe.exe" if os.name == "nt" else "probe")
        wanted = serde_dependencies(reader)
        if producer:
            wanted &= serde_dependencies(producer)
        serde_archives = [p for p in archives("serde_json", "serde_json") if p.stem.removeprefix("lib") in wanted]
        if not serde_archives:
            raise SystemExit("No shared Serde JSON archive matches the producer and reader")
        for serde in serde_archives:
            if producer is None:
                compiled_producer = Path(scratch) / f"lib{producer_name}.rlib"
                flags = ["--edition=2021", "--crate-name=" + producer_name, "--crate-type=rlib",
                         "--emit=link,metadata", "--out-dir", scratch, str((graph / "🏭️native-producer/🦀️.rs").resolve()),
                         *externs("serde_json", serde)]
                for package in ("semio-framework-hash", "semio-framework-toml-syntax"):
                    crate = package.replace("-", "_")
                    dependency = next(p for p in archives(package, crate) if p.stem.rsplit("-", 1)[-1] == p.parent.parent.name)
                    flags.extend(externs(crate, dependency))
                built = run_rustc(flags, scratch)
                if built.returncode != 0:
                    print(built.stdout, built.stderr, file=sys.stderr)
                    raise SystemExit(built.returncode)
            else:
                compiled_producer = producer
            flags = ["--test", "--edition=2021", "--crate-name=private_overlay_probe", "-o", str(exe), "-",
                     *externs(producer_name, compiled_producer), *externs(reader_name, reader), *externs("serde_json", serde)]
            result = run_rustc(flags, scratch, source_input=text)
            if result.returncode == 0:
                raise SystemExit(subprocess.run(
                    ["repo", "capacity", "run", "--memory=64", "--", str(exe),
                     "--exact", "tests::private_task_overlay_renders_only_its_verified_cut"], check=False,
                ).returncode)
            if "E0308" not in result.stderr and "E0460" not in result.stderr:
                print(result.stdout, result.stderr, file=sys.stderr)
                raise SystemExit(result.returncode)
        print(result.stdout, result.stderr, file=sys.stderr)
        raise SystemExit(result.returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
