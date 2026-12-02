"""🧷 Typecheck the current Puzzle 2D text-inverse library against an exact archived WASIp2 dependency graph."""

from collections import defaultdict
from functools import lru_cache
import json
import os
from pathlib import Path
import subprocess
import sys
import tomllib

root = Path.cwd()
ticket = Path(__file__).resolve().parent
generated = ticket / "🗑️generated"
lane = generated / "builder/lane-wasip2/b"
scopes = (lane / "prototype/build", lane / "wasm32-wasip2/prototype/build")
args = set(sys.argv[1:])
assert args <= {"--plan", "--warm-dependencies", "--artifact-v1", "--command-bridge"}, args
puzzle = root / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d"
if "--artifact-v1" in args:
    package = "semio-s-artifact-puzzle-2d-v1"
    unit = "2d681bd46cb57240"
    manifest = puzzle / "🏅️standards/🔖️1/📦️packages/🦀️rust/Cargo.toml"
else:
    package = "semio-s-artifact-puzzle-2d-text-inverse"
    unit = "d6ff8c8e91a44228"
    manifest, = puzzle.glob("**/🔤️text/↩️inverse/📦️packages/🦀️rust/Cargo.toml")
crate = package.replace("-", "_")
anchor = scopes[1] / package / unit / "fingerprint" / f"lib-{crate}.json"
specification = tomllib.loads(manifest.read_text())
assert specification["package"]["name"] == package
workspace = tomllib.loads((root / "🌎️hub/Cargo.toml").read_text())["workspace"]["package"]
index = defaultdict(list)
by_library = defaultdict(list)
for scope in scopes:
    for marker in scope.glob("*/*/fingerprint/lib-*"):
        if marker.suffix != ".json" and marker.stat().st_size == 16:
            index[int.from_bytes(bytes.fromhex(marker.read_text()), "little")].append(marker)
            by_library[marker.name].append(marker)


def dependencies(record):
    """🔗 Resolve the exact library hashes recorded by Cargo."""
    for _, alias, _, signature in json.loads(record.read_text())["deps"]:
        if alias == "build_script_build":
            continue
        choices = index[signature]
        if len(choices) > 1:
            choices = [item for item in choices if item.name == "lib-" + alias]
        if len(choices) != 1:
            raise SystemExit(f"Cannot resolve {alias}={signature} from {record.parents[2].name}")
        yield alias, choices[0]


@lru_cache(None)
def library(marker):
    """📦 Select the archived compiler artifact associated with a Cargo unit."""
    kind = marker.name.removeprefix("lib-")
    unit = marker.parents[1]
    matches = tuple((unit / "out").glob(f"*{kind}-{unit.name}.*"))
    for extension in (".rmeta", ".rlib", ".so", ".dylib", ".dll"):
        for path in matches:
            if path.suffix == extension:
                return path
    raise SystemExit(f"Missing archived compiler output for {marker}")


@lru_cache(None)
def closure(marker):
    """🧶 Collect the indexed target libraries needed to load the archived metadata."""
    if library(marker).suffix in (".so", ".dll", ".dylib"):
        return {marker}
    return {marker}.union(*(closure(child) for _, child in dependencies(marker.with_suffix(".json"))))


paths = {path for scope in scopes for path in scope.glob("*/*/out") if path.is_dir()}
output = generated / f"codex-{package.removeprefix('semio-s-artifact-puzzle-')}-wasip2"
if "--command-bridge" in args:
    assert "--artifact-v1" not in args
    output = generated / "codex-2d-command-bridge-wasip2"


def lex(name):
    """📝 Normalize the Cargo package name for rustc."""
    return name.replace("-", "_")


def compile_unit(unit_package, unit_manifest, unit_spec, unit_anchor, direct, source_override=None):
    """🦀 Compile the package's real library source with rustc's metadata checks enabled."""
    unit_crate = lex(unit_package)
    destination = output / f"lib{unit_crate}.rmeta"
    if "--plan" in args:
        print(f"Would typecheck {unit_package} against {len(direct)} libraries", flush=True)
        return destination
    output.mkdir(exist_ok=True)
    package_fields = unit_spec["package"]
    edition = workspace["edition"] if package_fields["edition"] == {"workspace": True} else package_fields["edition"]
    version = workspace["version"] if package_fields["version"] == {"workspace": True} else package_fields["version"]
    source = source_override or unit_manifest.parent / unit_spec["lib"]["path"]
    arguments = [str(source), "-o", str(destination),
                 "--target", "wasm32-wasip2", "--crate-name", unit_crate, f"--edition={edition}",
                 "--crate-type=rlib", "--emit=metadata", "--error-format=short", "--cap-lints=allow",
                 "-Z", "threads=1", "-Z", "unstable-options", "-C", "symbol-mangling-version=hashed",
                 "-C", "metadata=puzzle2d_wasip2_typecheck"]
    for feature in json.loads(json.loads(unit_anchor.read_text())["features"]):
        arguments.extend(("--cfg", f'feature="{feature}"'))
    for alias, artifact in direct.items():
        arguments.extend(("--extern", f"{alias}={artifact}"))
    for directory in sorted(paths | {output}):
        arguments.extend(("-L", f"dependency={directory}"))
    response = output / f"{unit_crate}.args"
    response.write_text("\n".join(arguments) + "\n")
    environment = {**os.environ, "CARGO_MANIFEST_DIR": str(unit_manifest.parent),
                   "CARGO_MANIFEST_PATH": str(unit_manifest), "CARGO_PKG_NAME": unit_package,
                   "CARGO_PKG_VERSION": version, "RUST_MIN_STACK": "134217728"}
    print(f"Checking {unit_package} with {len(direct)} prebuilt or isolated direct libraries", flush=True)
    subprocess.run(["repo", "tools", "exec", "--light", "rustc", "--", f"@{response}"],
                   check=True, cwd=unit_manifest.parent, env=environment)
    return destination


@lru_cache(None)
def authored_packages():
    """📚 Index the authored Puzzle 2D crates eligible for isolated fallback builds."""
    packages = {}
    for path in puzzle.glob("**/Cargo.toml"):
        spec = tomllib.loads(path.read_text())
        if "package" in spec and "lib" in spec:
            name = spec["package"]["name"]
            assert name not in packages, name
            packages[name] = (path, spec)
    return packages


@lru_cache(None)
def missing_dependency(name):
    """🛠 Typecheck only a missing authored Puzzle 2D dependency in the diagnostic output."""
    if name not in authored_packages():
        raise SystemExit(f"No compatible prebuilt library for {name}")
    path, spec = authored_packages()[name]
    records = list((scopes[1] / name).glob(f"*/fingerprint/lib-{lex(name)}.json"))
    if len(records) != 1:
        raise SystemExit(f"Cannot identify one archived unit for {name}: {len(records)} records")
    unit_anchor, = records
    return compile_unit(name, path, spec, unit_anchor, warm_dependencies(spec, unit_anchor))


def warm_dependencies(spec, record):
    """🔧 Use current warm library units and fill only missing authored Puzzle 2D modules."""
    direct = {}
    for _, alias, _, signature in json.loads(record.read_text())["deps"]:
        if alias == "build_script_build":
            continue
        declared = spec.get("dependencies", {}).get(alias, {})
        name = declared.get("package", alias)
        all_candidates = by_library["lib-" + lex(name)]
        target_candidates = [marker for marker in all_candidates if marker.is_relative_to(scopes[1])]
        candidates = target_candidates or [marker for marker in all_candidates
                                          if library(marker).suffix in (".so", ".dylib", ".dll")]
        if candidates:
            matching = [marker for marker in index[signature] if marker in candidates]
            pool = matching if matching and "--artifact-v1" in args else candidates
            selected = max(pool, key=lambda marker: marker.stat().st_mtime_ns)
            direct[alias] = library(selected)
        elif "--artifact-v1" in args:
            package_name = name if name in authored_packages() else name.replace("_", "-")
            direct[alias] = missing_dependency(package_name)
        else:
            raise SystemExit(f"No compatible prebuilt candidate for {alias} ({name})")
    return direct


if "--warm-dependencies" in args:
    direct = warm_dependencies(specification, anchor)
else:
    indexed = dict(dependencies(anchor))
    graph = set().union(*(closure(marker) for marker in indexed.values()))
    direct = {alias: library(marker) for alias, marker in indexed.items()}
    paths = {library(marker).parent for marker in graph}
    print(f"Resolved {len(direct)} direct libraries and {len(graph)} exact archived dependency units", flush=True)

if "--command-bridge" in args:
    editor = puzzle / "🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs"
    original = editor.read_text()
    start = original.index("    fn original_action_command_producer()")
    end = original.index("\n    }", start) + len("\n    }")
    template = """use semio_framework_value::DslValue;
use semio_plugin::{ArtifactOriginalCommandProducerFactory, Fault};
use semio_s_artifact_puzzle_2d_mut_any_10::editor::puzzle2d::snapshot::Puzzle2dCommand;
const PUZZLE2D_COMMAND_RAW_BYTES: usize = semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_RAW_BYTES;

pub struct Check;

pub trait EditorCheck {
    type Command;
    fn command_from_action(action: &str, args: &mut Option<DslValue>, original_fault: &mut Option<Fault>) -> Result<Self::Command, Fault>;
    fn original_action_command_producer() -> Option<&'static dyn ArtifactOriginalCommandProducerFactory<Self::Command>>;
}

impl EditorCheck for Check {
    type Command = Puzzle2dCommand;
    fn command_from_action(_: &str, _: &mut Option<DslValue>, _: &mut Option<Fault>) -> Result<Self::Command, Fault> {
        unreachable!()
    }
""" + original[start:end] + "\n}\n"
    if "--plan" not in args:
        output.mkdir(exist_ok=True)
    source = output / "bridge.rs"
    if "--plan" not in args:
        source.write_text(template)
    names = ("semio_framework_value", "semio_plugin", "semio_s_artifact_puzzle_2d_mut_any_10", "semio_s_plugin_puzzle_retained")
    compile_unit("puzzle-2d-command-bridge-check", manifest, specification, anchor,
                 {name: direct[name] for name in names}, source)
    assert editor.read_text() == original
    if "--plan" not in args:
        print("Exact Puzzle 2D command producer method typechecked with its real command and bridge types.", flush=True)
else:
    compile_unit(package, manifest, specification, anchor, direct)
    if "--plan" not in args:
        print(f"WASIp2 {package} typecheck passed.", flush=True)
