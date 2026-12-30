import json
import pathlib
import sys
import tomllib

workspace = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
norm = workspace / "🌎️hub/🧩️compositions/📕️norm"
owners = [
    norm / "🧩️component",
    norm / "🧩️extensions/📒️energy/🧩️component",
    norm / "🧩️extensions/📇️product-data/🧩️component",
]
contract = json.loads((norm / "🖥️app-surface/🧪️tests/🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
manifest_ids = {}
ports = {}
problems = []
for owner in owners:
    path = owner / "📦️packages/🦀️rust/Cargo.toml"
    cargo = tomllib.loads(path.read_text(encoding="utf-8"))
    metadata = cargo["package"]["metadata"]
    plugin = metadata["component"]["package"].removeprefix("semio:")
    editor_ids = {row["appId"] for row in contract["rows"] if row["appId"].startswith(f"s.{plugin}.") and row["appId"].endswith("#editor")}
    variants = metadata["semio"].get("playground", [])
    assigned = {variant["app"] for variant in variants}
    for app in sorted(assigned - editor_ids):
        problems.append(f"{plugin} does not own declared editor {app}")
    for app in sorted(editor_ids - assigned):
        problems.append(f"{plugin} playground metadata does not expose editor {app}")
    for variant in variants:
        key = variant["variant"]
        if key in manifest_ids:
            problems.append(f"Duplicate variant {key} in {manifest_ids[key]} and {plugin}")
        manifest_ids[key] = plugin
        for port in variant["ports"].values():
            if port in ports:
                problems.append(f"Duplicate port {port} in {ports[port]} and {plugin}/{key}")
            ports[port] = f"{plugin}/{key}"
    print(f"{plugin}: {', '.join(variant['variant'] for variant in variants)}")
for problem in problems:
    print(problem, file=sys.stderr)
raise SystemExit(1 if problems else 0)
