"""🧬 Typecheck the current Puzzle cursor source using real native domain and framework types."""

from functools import lru_cache
from hashlib import sha256
import json
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).resolve().parent
reference = ticket / "check-current-puzzle2d-lookup-native.py"
context = {"__file__": str(reference)}
exec(compile(reference.read_text().split('if sys.argv[1:] == ["--plan"]:', 1)[0], str(reference), "exec"), context)
standards = context["schema"]
owner = "semio-s-artifact-puzzle-2d-mutations"
crate = owner.replace("-", "_")
variant = sys.argv[1] if len(sys.argv) > 1 else "4f42074b95d310b5"
assert len(variant) == 16 and all(char in "0123456789abcdef" for char in variant)
record = context["build"] / owner / variant / "fingerprint" / f"lib-{crate}"
dependency = dict(context["dependency"](record.with_suffix(".json")))
names = (
    "semio_s_artifact_puzzle_2d_snapshot", "semio_s_artifact_puzzle_2d_records",
    "semio_framework_value", "semio_framework_value_persistent",
)
direct = {crate: record, **{name: dependency[name] for name in names}}
def library(item):
    try:
        return context["library"](item)
    except FileNotFoundError:
        unit = item.parents[1]
        name = item.name.removeprefix("lib-")
        metadata = unit / "out" / f"lib{name}-{unit.name}.rmeta"
        if metadata.is_file():
            return metadata
        raise


@lru_cache(None)
def closure(item):
    if library(item).suffix not in (".rlib", ".rmeta"):
        return {item}
    return {item}.union(*(closure(child) for _, child in context["dependency"](item.with_suffix(".json"))))


graph = set().union(*(closure(item) for item in direct.values()))
output = context["output"].parent / "puzzle2d-cursors-native"
output.mkdir(exist_ok=True)
lookup = standards / "📸️snapshot/🔎️lookup/🦀️.rs"
mutations = standards / "🧬️mutations"
preparation = mutations / "🟢️node/🌱create-node/🎮️prepare"
inverse = mutations / "🏷️literal-id-inverse/🦀️.rs"
watch = (lookup, lookup.parent / "🫳️borrowed/🦀️.rs", inverse, *preparation.glob("**/*.rs"))
before = [sha256(path.read_bytes()).hexdigest() for path in watch]
rust_path = lambda path: json.dumps(path.as_posix(), ensure_ascii=False)
harness = output / "cursors.rs"
harness.write_text(f"""
pub use semio_s_artifact_puzzle_2d_snapshot::Puzzle2dSnapshot;
pub mod standards {{
    pub mod v1 {{
        pub mod subsets {{
            pub mod any {{
                pub mod schema {{
                    pub use semio_s_artifact_puzzle_2d_records::standards::v1::subsets::any::schema::{{preparation, records}};
                    pub use semio_s_artifact_puzzle_2d_snapshot::standards::v1::subsets::any::schema::snapshot;
                    #[path = {rust_path(lookup)}] pub mod lookup;
                    pub mod mutations {{
                        pub use semio_s_artifact_puzzle_2d_mutations::standards::v1::subsets::any::schema::mutations::{{CreateNode, Puzzle2dMutation, create_node}};
                        #[path = {rust_path(preparation / "🦀️.rs")}] pub mod create_node_preparation;
                        #[path = {rust_path(inverse)}] pub mod literal_id_inverse;
                    }}
                }}
            }}
        }}
    }}
}}
""", encoding="utf-8")
args = [
    str(harness), "-o", str(output / "cursors.rmeta"), "--crate-name", "puzzle2d_cursors_current",
    "--edition=2024", "--crate-type=rlib", "--emit=metadata", "--error-format=short", "--cap-lints=allow",
]
for alias, item in direct.items():
    path = library(item)
    if path.suffix == ".rlib" and path.with_suffix(".rmeta").is_file():
        args.extend(("--extern", f"{alias}={path.with_suffix('.rmeta')}"))
    args.extend(("--extern", f"{alias}={path}"))
for directory in sorted({library(item).parent for item in graph}):
    args.extend(("-L", f"dependency={directory}"))
response = output / "cursors.args"
response.write_text("\n".join(args) + "\n")
print(f"Checking current cursor sources against mutation variant {variant} with {len(graph)} native dependencies", flush=True)
subprocess.run([context["rustc"], f"@{response}"], check=True)
assert before == [sha256(path.read_bytes()).hexdigest() for path in watch], "An audited cursor source changed during compilation"
