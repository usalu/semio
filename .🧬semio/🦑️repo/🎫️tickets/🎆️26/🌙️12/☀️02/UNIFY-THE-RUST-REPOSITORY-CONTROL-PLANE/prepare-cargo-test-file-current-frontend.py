"""🦀️ Link current Cargo test-file providers against the registered macOS release dependency frame."""
from hashlib import sha256
import json
import os
from pathlib import Path
import subprocess
import errno
import shutil
import sys
from urllib.parse import unquote
from collections import defaultdict

ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
routes = generated / "routes"
retained = generated / "cx"
test_rust = "--test-rust-owner" in sys.argv
refresh = "--refresh-cli" in sys.argv or test_rust
generator_only = "--generate-only" in sys.argv
output = generated / "trnative" if test_rust else generated / "cxlang" if refresh or generator_only else retained
output.mkdir(exist_ok=True)
graph_file = generated / ("workspace-language-envelope/macos-graph.json" if refresh
                          else "cli-test-strict-envelope/macos-graph.json")
producer_receipt = routes / ("coordinated-successor-release.log" if refresh
                            else "print-custody-corrected-release.log")
if test_rust:
    graph_file = generated / "af79_actual_output_envelope/macos-graph.json"
    producer_receipt = routes / "sealed-runs-corrected-release.log"
graph = json.loads(graph_file.read_bytes())["units"]
if test_rust:
    sealed = Path(json.loads((routes/"sealed-runs-successor-seal.json").read_bytes())["cut"])
    workspace = Path.cwd().resolve()
    for unit in graph:
        path = Path(unit["target"]["src_path"]).resolve()
        if path.is_relative_to(sealed):
            unit["target"]["src_path"] = str(workspace/path.relative_to(sealed))
target = "aarch64-apple-darwin"
profile_fields = ("opt_level", "debuginfo", "debug_assertions", "overflow_checks")
paths = defaultdict(set)
products = {}
def fetch_key(unit, package_field):
    return (unit[package_field].rsplit("#", 1)[-1],
            unit["target"]["name"], tuple(unit["target"]["kind"]), tuple(sorted(unit["features"])),
            *(unit["profile"][key] for key in profile_fields))

for line in producer_receipt.open():
    if line.startswith('{"reason":"compiler-artifact"'):
        unit = json.loads(line)
        for word in unit["filenames"]:
            artifact = Path(word)
            if artifact.suffix in (".rlib", ".dylib") and artifact.is_file():
                paths[fetch_key(unit, "package_id")].add(artifact)
    elif line.startswith('{"reason":"build-script-executed"'):
        row = json.loads(line)
        products[row["package_id"].rsplit("#", 1)[-1]] = row["out_dir"]

compiled = {}
directories = sorted({path.parent for rows in paths.values() for path in rows})
owned_directories = [output] if refresh else [output, retained]
search = [word for directory in dict.fromkeys([*owned_directories, *directories])
          for word in ("-L", "dependency=" + str(directory))]
if test_rust and not generator_only:
    dependencies = output / "deps"
    dependencies.mkdir(exist_ok=True)
    def retain(artifact):
        dest = dependencies/artifact.name
        if not dest.exists():
            try:
                os.link(artifact,dest)
            except OSError as error:
                if error.errno != errno.EXDEV:
                    raise
                with artifact.open("rb") as source, dest.open("xb") as target_file:
                    shutil.copyfileobj(source,target_file,1024*1024)
        if not dest.samefile(artifact):
            with artifact.open("rb") as left,dest.open("rb") as right:
                from hashlib import file_digest
                assert file_digest(left,"sha256").digest()==file_digest(right,"sha256").digest(),artifact
        return dest
    for key, artifacts in list(paths.items()):
        saved = set()
        for artifact in artifacts:
            saved.add(retain(artifact))
            if artifact.with_suffix(".rmeta").is_file():
                retain(artifact.with_suffix(".rmeta"))
        paths[key]=saved
    search=["-L","dependency=.","-L","dependency=deps"]
owners = ("semio_framework_agent_sessions", "semio_framework_repo_remote_execution_status",
          "semio_framework_repo_test_runner", "semio_framework_print_tectonic_custody",
          "semio_framework_repo_tool_report", "semio_framework_repo_cli")
cli, = [unit for unit in graph if unit["target"]["name"] == "semio_framework_repo_cli"]
binary_unit = next((unit for unit in graph if unit["target"]["name"] == "repo"), cli)
cli_root = Path(cli["target"]["src_path"]).resolve().parent
entry = cli_root / "🚪️entrypoint/🦀️.rs"
cli_products = output / "out" if refresh or generator_only else generated / "current-native-root-build"
language_paths = [entry, cli_root / "🧭️repo-cli/🚪️entrypoint/🦀️.rs",
                  cli_root.parent / "📚️library/🏗️build/🗂️queries/🏭️catalogues/🦀️.rs"]
if test_rust:
    domain = next(cli_root.parent.glob("📚*/🏗️build/🦀️test-rust"))
    language_paths += [next(cli_root.parent.glob("🏃️test-runner/🦀️.rs")),domain/"🦀️.rs",domain/"⌨️command/🦀️.rs",domain/"🔣️.json",
                       cli_root/"🧭️repo-cli/🦀️.rs",next(domain.parent.glob("⚙️operations/🔣️catalog.json")),
                       next(cli_root.glob("🧭*/🧰*/🚀*/🧒*/🦀*.rs"))]
language_inputs = {str(path): sha256(path.read_bytes()).hexdigest() for path in language_paths} if refresh else {}
def build(unit, source, target_path, name, kind, fresh):
    opts = ["--target=" + target, "--edition=" + unit["target"]["edition"], "--crate-name=" + name,
            kind, "-Cdebuginfo=0", "-Copt-level=0", *search]
    if test_rust:
        opts += ["-Cembed-bitcode=yes"]
        if kind == "--crate-type=bin":
            opts += ["-Clto=thin"]
    for feature in unit["features"]:
        opts.extend(["--cfg", f'feature="{feature}"'])
    package = unit["pkg_id"].rsplit("#", 1)[-1]
    manifest = unquote(unit["pkg_id"].split("#", 1)[0].removeprefix("path+file://"))
    if test_rust and Path(manifest).is_relative_to(sealed):
        manifest = str(workspace/Path(manifest).relative_to(sealed))
    env = {**os.environ, "CARGO_MANIFEST_DIR": manifest, "CARGO_PKG_VERSION": package.rsplit("@", 1)[-1],
           "SEMIO_BUILD_MODE": "release",
           "OUT_DIR": str(cli_products) if name in ("repo", "semio_framework_repo_cli", "build_script_build")
           else products.get(package, str(output))}
    for edge in unit["dependencies"]:
        child = graph[edge["index"]]
        child_name = child["target"]["name"]
        if child["target"]["kind"] == ["custom-build"]:
            continue
        selected = compiled.get(child_name)
        if selected is None:
            available = paths[fetch_key(child, "pkg_id")]
            assert len(available) == 1, (name, child_name, available)
            selected, = available
            metadata = selected.with_suffix(".rmeta")
            if metadata.is_file():
                if kind in ("--crate-type=bin", "--test"):
                    opts.extend(["--extern", f'{edge["extern_crate_name"]}={selected}'])
                selected = metadata
        opts.extend(["--extern", f'{edge["extern_crate_name"]}={selected}'])
    if name == "repo" and unit is cli:
        opts.extend(["--extern", "semio_framework_repo_cli=" + str(compiled["semio_framework_repo_cli"])])
    print(f"Compiling {name} {kind}", flush=True)
    command = ["repo", "--lang=en", "tools", "exec", "--light", "rustc", "--"]
    if generator_only:
        grant = json.loads(os.environ["SEMIO_HOST_CAPACITY_PLAN"])
        assert grant["id"] == os.environ["SEMIO_HOST_CAPACITY_GRANT"] and grant["memoryMegabytes"] >= 768
        command = [Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"]
    if test_rust and not generator_only:
        command[1:1] = ["--repo",str(workspace)]
        opts = [word.replace(str(output)+"/","") if "=" in word else word for word in opts]
    subprocess.run([*command, *opts, source, "-o", target_path], env=env, cwd=output if test_rust else None, check=True)
    print(f"{target_path.name} {target_path.stat().st_size} {sha256(target_path.read_bytes()).hexdigest()}", flush=True)
    if fresh:
        compiled[name] = target_path

def produce_generators():
    generator, = [unit for unit in graph if unit["pkg_id"] == cli["pkg_id"]
                  and unit["target"]["kind"] == ["custom-build"] and unit["mode"] == "build"]
    if test_rust:
        executable = None
        for line in producer_receipt.open():
            if not line.startswith('{"reason":"compiler-artifact"'):
                continue
            frame = json.loads(line)
            if frame["package_id"] == generator["pkg_id"] and frame["target"]["kind"] == ["custom-build"]:
                executable, = map(Path,frame["filenames"])
        assert executable is not None and executable.is_file()
        manifest = Path(generator["target"]["src_path"]).parent
        for path in [Path(generator["target"]["src_path"]),language_paths[2],
                     next(cli_root.glob("🧭*/🌳*/root.json")),next(cli_root.parent.glob("🚀*/🗂*/🔣️.json")),
                     next(cli_root.parent.glob("📚*/🏗️build/🚪️door/🔣️.json"))]:
            assert path.read_bytes() == (sealed/path.relative_to(workspace)).read_bytes(),path
        cli_products.mkdir(exist_ok=True)
        result = subprocess.run([executable],cwd=manifest,env={**os.environ,"CARGO_MANIFEST_DIR":str(manifest),"OUT_DIR":str(cli_products)},capture_output=True,check=True)
        (output/"generator.log").write_bytes(result.stdout+result.stderr)
        verbs=(cli_products/"build-verbs.rs").read_text()
        assert 'run: super::test_rust::try_run' in verbs
        return
    inputs = [Path(generator["target"]["src_path"]).resolve(), language_paths[-1]]
    before = {str(path): sha256(path.read_bytes()).hexdigest() for path in inputs}
    cli_products.mkdir(exist_ok=True)
    receipt = output / "generated-from.json"
    if receipt.is_file() and (cli_products / "build-verbs.rs").is_file():
        prior = json.loads(receipt.read_bytes())
        observed = sha256((cli_products / "build-verbs.rs").read_bytes()).hexdigest()
        if prior == {"inputs": before, "buildVerbs": observed}:
            return
    generator_program = output / "generate"
    build(generator, generator["target"]["src_path"], generator_program,
          "build_script_build", "--crate-type=bin", False)
    manifest_directory = Path(generator["target"]["src_path"]).parent
    subprocess.run([generator_program], cwd=manifest_directory, env={**os.environ,
        "CARGO_MANIFEST_DIR": str(manifest_directory), "OUT_DIR": str(cli_products)}, check=True)
    assert {str(path): sha256(path.read_bytes()).hexdigest() for path in inputs} == before
    verbs = sha256((cli_products / "build-verbs.rs").read_bytes()).hexdigest()
    receipt.write_text(json.dumps({"inputs": before, "buildVerbs": verbs}) + "\n")

if generator_only:
    produce_generators()
    sys.exit(0)

if refresh:
    produce_generators()
    if test_rust:
        for name in ("semio_framework_repo_scheduler_ticket", "semio_framework_repo_test_runner"):
            unit, = [unit for unit in graph if unit["target"]["name"] == name and unit["mode"] == "build"]
            build(unit, unit["target"]["src_path"], output/f"lib{name}.rlib", name, "--crate-type=rlib", True)
    build(cli, cli["target"]["src_path"], output / "libsemio_framework_repo_cli.rlib",
          "semio_framework_repo_cli", "--crate-type=rlib", True)
elif "--link-only" in sys.argv:
    recorded = {parts[0]: parts[2] for line in (routes / "cargo-test-file-current-frontend-matched.log").read_text().splitlines()
                if (parts := line.split()) and len(parts) == 3 and parts[0].endswith(".rlib") and parts[1].isdigit()}
    for name in owners:
        path = retained / f"lib{name}.rlib"
        assert sha256(path.read_bytes()).hexdigest() == recorded[path.name]
        compiled[name] = path
else:
    for name in owners:
        unit, = [unit for unit in graph if unit["target"]["name"] == name]
        build(unit, unit["target"]["src_path"], output / f"lib{name}.rlib", name, "--crate-type=rlib", True)
binary = output / "repo"
build(binary_unit, entry, binary, "repo", "--crate-type=bin", False)
if refresh:
    assert {str(path): sha256(path.read_bytes()).hexdigest() for path in language_paths} == language_inputs
    digest = sha256(binary.read_bytes()).hexdigest()
    frozen = generated / (("test-rust-" if test_rust else "language-")+digest[:16])
    frozen.mkdir()
    binary.chmod(0o555)
    binary.rename(frozen / "repo")
    generated_verbs = sha256((cli_products / "build-verbs.rs").read_bytes()).hexdigest()
    (frozen / "sources.json").write_text(json.dumps({"binary": digest, "files": language_inputs,
                                                    "buildVerbs": generated_verbs,
                                                    "cargoGraphSha256": sha256(graph_file.read_bytes()).hexdigest(),
                                                    "compilerFramesSha256": sha256(producer_receipt.read_bytes()).hexdigest()}) + "\n")
    print(f"{frozen / 'repo'} {digest}", flush=True)
if "--test" in sys.argv:
    build(cli, cli["target"]["src_path"], output / "cli-tests", "semio_framework_repo_cli", "--test", False)
    subprocess.run([output / "cli-tests", *sys.argv[sys.argv.index("--test") + 1:]], check=True)
