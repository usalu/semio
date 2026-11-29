"""Generates the cad no-op and rejected mutation vectors from the committed applied vectors and writes
them under the artifact subset's fixtures; prints the scenario table the feature and the manifest take.
Re-running regenerates the same bytes. Outcomes are decided here from the spec (never read back from
the Rust code) and then held against the Rust production code and the Python oracle by their replays."""
import copy
import json
import pathlib

SUBSET = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any")
FIXTURES = SUBSET / "🧪️tests/🧫️fixtures/🧬️mutations"
NO_OP = "🔁️warns"
REFUSES = "🚫️refuses"


def kind_dir(kind):
    exact = [d for d in FIXTURES.iterdir() if d.is_dir() and d.name.endswith(kind) and "-" not in d.name[: len(d.name) - len(kind)]]
    assert len(exact) == 1, (kind, exact)
    return exact[0]


def applied_dir(kind):
    scenarios = [d for d in kind_dir(kind).iterdir() if d.is_dir() and (d / "🎯️outcome/🔣️.json").exists() and json.loads((d / "🎯️outcome/🔣️.json").read_text(encoding="utf8"))["status"] == "applied"]
    scenarios = [d for d in scenarios if d.name not in (NO_OP, REFUSES) and not d.name.startswith(REFUSES)]
    assert len(scenarios) == 1, (kind, scenarios)
    return scenarios[0]


def load(directory, *parts):
    return json.loads(pathlib.Path(directory, *parts).read_text(encoding="utf8"))


def dump(path, document):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(document, ensure_ascii=False, indent=2) + "\n", encoding="utf8")


def write_vector(kind, name, before, mutation, outcome, diff):
    target = kind_dir(kind) / name
    dump(target / "📸️snapshot/⬅️before/🔣️.json", before)
    dump(target / "📸️snapshot/➡️after/🔣️.json", before)
    dump(target / "🦠️mutation/🔣️.json", mutation)
    dump(target / "🎯️outcome/🔣️.json", outcome)
    diff_target = target / "🔺️diff"
    if diff is None:
        diff_target.mkdir(parents=True, exist_ok=True)
        (diff_target / "🚫️.absent").write_text("", encoding="utf8")
    else:
        dump(diff_target / "🔣️.json", diff)


def null_diff(applied_diff):
    return {key: None for key in applied_diff}


NO_OP_KINDS = ["change-reference-hidden", "change-reference-locked", "change-reference-width", "create-building-model", "create-energy-model", "create-shape-model", "create-structure-classic-model", "delete-building-model", "delete-energy-model", "delete-shape-model", "delete-structure-classic-model", "move-reference", "rename-node", "replace-reference-media", "replace-references"]
rows = []


def record(kind, status, name, scenario_id):
    rows.append({"kind": kind, "status": status, "directory": kind_dir(kind).name, "scenarioDirectory": name, "scenarioId": scenario_id})


for kind in NO_OP_KINDS:
    applied = applied_dir(kind)
    after = load(applied, "📸️snapshot/➡️after/🔣️.json")
    mutation = load(applied, "🦠️mutation/🔣️.json")
    diff = null_diff(load(applied, "🔺️diff/🔣️.json"))
    write_vector(kind, NO_OP, after, mutation, {"status": "no-op", "messages": [{"level": "warning", "code": "mutation.no-op"}]}, diff)
    record(kind, "no-op", NO_OP, "repeats-the-applied-mutation")


def refuse(kind, suffix, scenario_id, before, mutation, code, path):
    name = REFUSES + suffix
    write_vector(kind, name, before, mutation, {"status": "rejected", "code": code, "path": path}, None)
    record(kind, "rejected", name, scenario_id)


for kind, reference in [("change-reference-hidden", "ref-missing"), ("change-reference-locked", "ref-missing"), ("change-reference-width", "ref-missing"), ("move-reference", "ref-missing"), ("replace-reference-media", "ref-missing")]:
    applied = applied_dir(kind)
    before = load(applied, "📸️snapshot/⬅️before/🔣️.json")
    mutation = load(applied, "🦠️mutation/🔣️.json")
    mutation["referenceId"] = reference
    refuse(kind, "", "refuses-a-missing-reference", before, mutation, "mutation.target-missing", [mutation["modelDefinitionId"], reference])

applied = applied_dir("rename-node")
mutation = load(applied, "🦠️mutation/🔣️.json")
mutation["nodeId"] = "node-missing"
refuse("rename-node", "", "refuses-a-missing-node", load(applied, "📸️snapshot/⬅️before/🔣️.json"), mutation, "mutation.target-missing", ["node-missing"])

for kind, id_field, scenario in [("delete-node", "nodeId", "refuses-a-node-that-is-gone"), ("delete-drawing", "childId", "refuses-a-drawing-that-is-gone")]:
    applied = applied_dir(kind)
    mutation = load(applied, "🦠️mutation/🔣️.json")
    refuse(kind, "", scenario, load(applied, "📸️snapshot/➡️after/🔣️.json"), mutation, "mutation.target-missing", [mutation[id_field]])

applied = applied_dir("create-drawing")
mutation = load(applied, "🦠️mutation/🔣️.json")
refuse("create-drawing", "", "refuses-a-duplicate-drawing-id", load(applied, "📸️snapshot/➡️after/🔣️.json"), mutation, "mutation.duplicate-id", [mutation["childId"]])
applied = applied_dir("create-node")
mutation = load(applied, "🦠️mutation/🔣️.json")
refuse("create-node", "", "refuses-a-duplicate-node-id", load(applied, "📸️snapshot/➡️after/🔣️.json"), mutation, "mutation.duplicate-id", [mutation["node"]["id"]])

for kind in ["create-shape-model", "create-building-model", "create-energy-model", "create-structure-classic-model"]:
    applied = applied_dir(kind)
    mutation = load(applied, "🦠️mutation/🔣️.json")
    mutation["target"]["dialect"]["subset"] = "brep"
    refuse(kind, "", "refuses-a-foreign-child-domain", load(applied, "📸️snapshot/⬅️before/🔣️.json"), mutation, "mutation.invariant", [mutation["childId"]])

applied = applied_dir("create-brep")
mutation = load(applied, "🦠️mutation/🔣️.json")
before = load(applied, "📸️snapshot/⬅️before/🔣️.json")
mutation["index"] = len(before["breps"]) + 5
refuse("create-brep", "", "refuses-an-index-past-the-end", before, mutation, "mutation.invariant", [mutation["childId"]])
applied = applied_dir("delete-brep")
mutation = load(applied, "🦠️mutation/🔣️.json")
refuse("delete-brep", "", "refuses-a-brep-that-is-gone", load(applied, "📸️snapshot/➡️after/🔣️.json"), mutation, "mutation.target-missing", [mutation["childId"]])

summary = {"applied": {kind: {"directory": kind_dir(kind).name, "scenarioDirectory": applied_dir(kind).name} for kind in ["create-brep", "delete-brep"]}, "outcomes": rows}
pathlib.Path("/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END/🗑️generated/stubs-outcome-scenarios.json").write_text(json.dumps(summary, ensure_ascii=False, indent=2), encoding="utf8")
print(len(rows), "outcome vectors")
