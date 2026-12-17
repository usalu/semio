"""🧪 Run exact scoped input laws and the physical pin through cached graph dependencies."""
from pathlib import Path
import json
import os
import re
import subprocess
import sys
import tempfile

lane = Path(sys.argv[1]).resolve()
snapshot = lane.parents[1] / "semio-snapshot-root.json"
workspace = Path(json.loads(snapshot.read_text())["root"]) if snapshot.is_file() and os.environ.get("SEMIO_SCOPED_INPUTS_FROZEN") == "1" else Path.cwd()
framework = workspace / "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🕸️graph"
crate = "semio_framework_repo_library_build_graph"
source = framework / "🦀️rust/🦀️.rs"
directories = sorted(folder for folder in lane.glob("*/*/out") if folder.is_dir())
compiler = os.environ.get("SEMIO_SCOPED_INPUTS_RUSTC")
sdk = os.environ.get("SEMIO_SCOPED_INPUTS_MACOS_SDK")
rustc = [str(Path(compiler).resolve(strict=True))] if compiler else ["repo", "tools", "exec", "--light", "rustup", "--", "run", "nightly-2026-07-20", "rustc"]
link = []
if sdk:
    located = subprocess.run(rustc + ["--print", "target-libdir"], capture_output=True, text=True, check=True)
    linker = Path(located.stdout.splitlines()[-1]).parent / "bin/rust-lld"
    link = ["-Zunstable-options", "-Clinker-flavor=darwin-lld", "-Clinker=" + str(linker)]

archives = {}
for folder in directories:
    for artifact in folder.glob("lib*.rlib"):
        name, suffix = artifact.stem.removeprefix("lib").rsplit("-", 1)
        archives.setdefault(name, {})[suffix] = artifact

def external(crate, path):
    return [f"--extern={crate}={artifact}" for artifact in (path, path.with_suffix(".rmeta")) if artifact.is_file()]

def dependencies(crate):
    archive = next(path for suffix, path in archives[crate].items() if suffix == path.parent.parent.name)
    result = subprocess.run(rustc + ["-Zls=root", str(archive.with_suffix(".rmeta"))], capture_output=True, text=True, check=True)
    names = re.findall(r"^\d+ ((?:\w|_)+)-([a-f0-9]+) hash ", result.stdout + "\n" + result.stderr, re.MULTILINE)
    flags = []
    for name, suffix in names:
        artifact = archives.get(name, {}).get(suffix)
        if artifact:
            flags.extend(external(name, artifact))
    return flags

generated = Path(__file__).parent / "🗑️generated"
generated.mkdir(exist_ok=True)
try:
    with tempfile.TemporaryDirectory(prefix="scoped-input-", dir=generated) as work:
        scratch = Path(work).resolve()
        args = scratch / "rustc-args"
        exe = scratch / ("probe.exe" if os.name == "nt" else "probe")
        env = {**os.environ, "CARGO_PKG_VERSION": "0.1.0", "TMPDIR": str(scratch), "TMP": str(scratch), "TEMP": str(scratch)}
        if sdk:
            env["SDKROOT"] = str(Path(sdk).resolve(strict=True))
        reader = os.environ.get("SEMIO_SCOPED_INPUTS_READER") == "1"
        if reader:
            harness = scratch / "reader.rs"
            harness.write_text(r"""
use semio_framework_repo_library_build_graph::{projection::current, public_catalogue};
use std::time::Instant;

fn main() {
    let workspace = std::env::current_dir().unwrap().canonicalize().unwrap();
    let stem = workspace.join(".cache/b/g");
    let heads = ["m", "native"].map(|branch| stem.join(branch).join("generations/current.json"));
    let physical = |path: &std::path::Path| {
        (std::fs::read(path).unwrap(), std::fs::metadata(path).unwrap().modified().unwrap())
    };
    let before = heads.each_ref().map(|path| physical(path));
    let backend = public_catalogue::storage_backend(&workspace, &|key| std::env::var(key).ok(), &|| false).unwrap();
    let target = "@semio-tech/framework-process:test-agent-sessions:release";
    let progress = std::cell::RefCell::new(Vec::new());
    let result = current::read_task_inputs(
        &workspace, &workspace.join(".cache/b"), backend, target,
        Instant::now() + public_catalogue::Query::duration(), &|| false, &|detail| {
            eprintln!("{detail}");
            progress.borrow_mut().push(detail.to_owned());
        },
    );
    assert_eq!(before, heads.each_ref().map(|path| physical(path)));
    let output = result.unwrap();
    assert!(progress.borrow().iter().any(|value| value == "inputs-owner-scoped"));
    let expected = std::fs::read_to_string(std::env::var("SEMIO_SCOPED_INPUTS_REFERENCE").unwrap()).unwrap();
    assert_eq!(format!("{}\n", output.document.trim_end_matches('\n')), expected);
    print!("{expected}");
}
""", encoding="utf-8")
            held = next(path for suffix, path in archives[crate].items() if suffix == path.parent.parent.name)
            flags = ["--edition=2021", str(harness), "-o", str(exe), *link, *external(crate, held)]
        else:
            flags = ["--edition=2021", "--crate-name=" + crate, str(source), "--test", "-o", str(exe), *link, *dependencies(crate)]
        flags += ["-Ldependency=" + str(folder) for folder in directories]
        args.write_text("\n".join(flags) + "\n", encoding="utf-8")
        subprocess.run(rustc + ["@" + str(args)], check=True, env=env)
        env["SEMIO_SCOPED_INPUTS_PIN"] = str(Path(".cache/b/g/m/generations").resolve())
        if len(sys.argv) > 2:
            env["SEMIO_SCOPED_INPUTS_REFERENCE"] = str(Path(sys.argv[2]).resolve())
        selection = "projects_the_physically_pinned_test_target" if os.environ.get("SEMIO_SCOPED_INPUTS_FROZEN") == "1" else "assembly::task_inputs::tests::"
        invocation = [str(exe)] if reader else [str(exe), selection, "--include-ignored", "--nocapture"]
        raise SystemExit(subprocess.run(invocation, check=False, env=env).returncode)
finally:
    try:
        generated.rmdir()
    except OSError:
        pass
