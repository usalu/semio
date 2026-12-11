"""🧷️ Type-check live Curation source with the dependencies emitted by the managed pass."""
import collections
import json
import os
from pathlib import Path
import subprocess
import sys

ticket = Path(__file__).parent.resolve()
logs = Path(".cache/b/r/m/components/runs/wrt2Tbg/l")
plan = json.loads((logs / "unit-graph-prototype-00-lean.json").read_text())
units = plan["units"]
target = sys.argv[1]
unit = next(unit for unit in units if unit["target"]["name"] == target and unit["mode"] == "build")
graph_source = Path(unit["target"]["src_path"])
cut = Path.home() / ".l/3f08/c/b9dbccc71cf5"
live = (Path.cwd() / graph_source.relative_to(cut)).resolve()
artifacts = collections.defaultdict(list)
library_dirs = set()
with (logs / "cargo-prototype-00-lean.jsonl").open() as stream:
    for line in stream:
        try:
            row = json.loads(line)
        except ValueError:
            continue
        if row.get("reason") != "compiler-artifact":
            continue
        for path in map(Path, row["filenames"]):
            if path.suffix not in (".rmeta", ".rlib", ".dylib") or not path.is_file():
                continue
            artifacts[row["package_id"], row["target"]["name"]].append(path)
            library_dirs.add(path.parent)
externs = []
for dependency in unit["dependencies"]:
    producer = units[dependency["index"]]
    if producer["mode"] != "build":
        continue
    paths = artifacts[producer["pkg_id"], producer["target"]["name"]]
    paths = [path for path in paths if ("wasm32-wasip2" in path.parts) == (producer["platform"] == "wasm32-wasip2")]
    assert paths, f'Missing managed artifact for {producer["target"]["name"]}'
    selected = next((path for path in paths if path.suffix == ".rmeta"), paths[-1])
    externs.extend(["--extern", f'{dependency["extern_crate_name"]}={selected}'])
out = ticket / "🗑️generated/native-dec10"
args = ["--edition", unit["target"]["edition"], "--crate-name", target, "--crate-type=lib",
        "--target=wasm32-wasip2", "--emit=metadata", "-o", str(out / f"lib{target}.rmeta"),
        str(live), *externs]
args.extend(arg for d in sorted(library_dirs) for arg in ("-L", f"dependency={d}"))
args.extend(arg for feature in unit["features"] for arg in ("--cfg", f'feature="{feature}"'))
response = out / f"{target}.args"
response.write_text("\n".join(args))
rustc = Path.home() / ".rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc"
subprocess.run([rustc, f"@{response}"], env=dict(os.environ, CARGO_MANIFEST_DIR=str(live.parent)),
               check=True, timeout=45)
print("Pinned rustc type-checked", target, "against the managed Cargo dependencies")
