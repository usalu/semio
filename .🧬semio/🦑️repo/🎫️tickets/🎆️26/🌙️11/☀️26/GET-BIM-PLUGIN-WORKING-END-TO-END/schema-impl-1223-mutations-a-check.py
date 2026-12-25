"""✅️ Checks the wired fixtures of part mutations-a (operations, inverses, diffs) against the JSON mirrors and every written Rust file with `rustfmt`. Run with `python3 -I`."""
import json
import pathlib
import subprocess

HERE = pathlib.Path(__file__).resolve().parent
NAMES = ("02-pins", "04-hatches", "05-dimensions-spots", "06-details-drafting", "07-callouts", "08-override-concurrency", "08-view-templates", "09-line-styles", "14-winders", "18-roof-shapes", "24-units-project", "25-georeference")
source = (HERE / "schema-mirrors-1223-fixtures.py").read_text().split("def mutation(entry)")[0]
shared = {"__file__": str(HERE / "schema-mirrors-1223-fixtures.py")}
exec(source, shared)
check, diff = shared["check"], shared["diff"]
BY_NAME = {s["properties"]["mutation"]["const"]: s for s in shared["registry"].values() if "/mutation/" in s["$id"]}
counts = {"operations": 0, "diffs": 0}
errors = []


def operation(value, at):
    schema = BY_NAME.get(value["mutation"])
    if schema is None:
        errors.append(f"{at}: unknown mutation {value['mutation']}")
        return
    counts["operations"] += 1
    errors.extend(f"{at} {value['mutation']} {e}" for e in check(value, schema, schema))


def walk(node, at):
    if isinstance(node, list):
        for i, item in enumerate(node):
            walk(item, f"{at}[{i}]")
    elif isinstance(node, dict):
        if isinstance(node.get("mutation"), dict):
            if node.get("outcome") == "applied" or "code" in node and node["code"] != "Invariant":
                operation(node["mutation"], at)
            for i, inverse in enumerate(node.get("inverse", [])):
                operation(inverse, f"{at}.inverse[{i}]")
            if "diff" in node:
                counts["diffs"] += 1
                errors.extend(f"{at} diff {e}" for e in check(node["diff"], diff, diff))
            return
        for key, value in node.items():
            walk(value, f"{at}.{key}")


for name in NAMES:
    walk(json.loads((HERE / "schema-fixtures-1223" / f"{name}.json").read_text()), name)
root = pathlib.Path.home() / ".frz/features1223"
written = [p for p in (root / "✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model").rglob("*.rs") if p.stat().st_mtime > (HERE / "schema-impl-1223-rust.md").stat().st_mtime]
for path in written:
    run = subprocess.run(["rustfmt", "--edition", "2021", "--emit", "stdout"], input=path.read_text(), capture_output=True, text=True)
    if run.returncode:
        errors.append(f"rustfmt {path.relative_to(root)}: {run.stderr.splitlines()[:3]}")
print(counts, "rust files parsed:", len(written))
print("\n".join(errors) or "OK")
