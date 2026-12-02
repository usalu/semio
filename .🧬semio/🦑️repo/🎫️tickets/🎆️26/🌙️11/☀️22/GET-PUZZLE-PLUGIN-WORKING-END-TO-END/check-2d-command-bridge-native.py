"""📏️ Typecheck the exact current bridge method against the archived real 2D traits and types."""
from functools import lru_cache
from hashlib import sha256
import json
from pathlib import Path
import subprocess

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
ctx = {"__file__": str(reference)}
exec(compile(reference.read_text().split('print("Compiling current snapshot library', 1)[0], str(reference), "exec"), ctx)
record = ctx["build"] / "semio-s-artifact-puzzle-2d-v1/4025d02fa9bcc2c4/fingerprint/lib-semio_s_artifact_puzzle_2d_v1"
deps = dict(ctx["dependency"](record.with_suffix(".json")))
direct = {"semio_s_artifact_puzzle_2d_v1": record, **{name: deps[name] for name in ("semio_plugin", "semio_s_plugin_puzzle_retained")}}
def library(item):
    try:
        return ctx["library"](item)
    except FileNotFoundError:
        unit = item.parents[1]
        metadata = unit / "out" / f"lib{item.name.removeprefix('lib-')}-{unit.name}.rmeta"
        if metadata.is_file():
            return metadata
        raise
@lru_cache(None)
def closure(item):
    if library(item).suffix not in (".rlib", ".rmeta"):
        return {item}
    return {item}.union(*(closure(child) for _, child in ctx["dependency"](item.with_suffix(".json"))))
graph = set().union(*(closure(item) for item in direct.values()))
source = Path.cwd() / "✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧠️artifact-editor/🦀️.rs"
before = sha256(source.read_bytes()).digest()
text = source.read_text()
start = text.index("    fn original_action_command_producer()")
end = text.index("\n    }", start) + len("\n    }")
method = text[start:end]
output = ticket / "🗑️generated/2d-command-bridge-native"
output.mkdir(exist_ok=True)
harness = output / "bridge.rs"
harness.write_text("""use semio_plugin::ArtifactEditor;
use semio_s_artifact_puzzle_2d_v1::editor::puzzle2d::Puzzle2dPlayApp;
type Command = <Puzzle2dPlayApp as ArtifactEditor>::Command;
const PUZZLE2D_COMMAND_RAW_BYTES: usize = semio_s_plugin_puzzle_retained::PUZZLE_IMPORT_RAW_BYTES;
trait BridgeCheck: ArtifactEditor<Command=Command> {
""" + method + "\n}\nimpl BridgeCheck for Puzzle2dPlayApp {}\n")
args = [str(harness), "-o", str(output / "bridge.rmeta"), "--crate-name", "puzzle2d_bridge_check", "--edition=2021", "--crate-type=rlib", "--emit=metadata", "--error-format=short", "--cap-lints=allow", "-Z", "threads=1"]
for name, item in direct.items():
    artifact = library(item)
    if artifact.suffix == ".rlib" and artifact.with_suffix(".rmeta").is_file():
        args.extend(("--extern", f"{name}={artifact.with_suffix('.rmeta')}"))
    args.extend(("--extern", f"{name}={artifact}"))
for directory in sorted({library(item).parent for item in graph}):
    args.extend(("-L", f"dependency={directory}"))
response = output / "bridge.args"
response.write_text("\n".join(args) + "\n")
print(f"Checking exact bridge method against archived real 2D and plugin traits ({len(graph)} dependencies)", flush=True)
subprocess.run([ctx["rustc"], f"@{response}"], check=True)
assert before == sha256(source.read_bytes()).digest()
