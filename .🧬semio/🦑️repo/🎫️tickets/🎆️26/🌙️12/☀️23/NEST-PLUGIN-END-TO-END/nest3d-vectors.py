"""Writes one vector folder per case of the nest3d mutation fixtures, with the delta and outcome of the Python oracle."""
import importlib.util
import json
import pathlib

repo = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "AGENTS.md").is_file())
subset = repo / "✏️s/🔌️plugins/🪺️nest/🗿️artifacts/🧊️3d/🏅️standards/🔖️1/🪆️subsets/✳️any"
spec = importlib.util.spec_from_file_location("oracle", subset / "🔮️oracles/🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)

SCENARIOS = {
    "create-part": ("🧩️create-part", "🧩️inserts", "inserts-a-part-in-id-order"),
    "create-part-duplicate": ("🧩️create-part", "🚫️duplicate", "refuses-a-taken-id"),
    "delete-part": ("🗑️delete-part", "🗑️removes", "removes-a-part-and-its-placements"),
    "delete-part-missing": ("🗑️delete-part", "🚫️missing", "refuses-an-unknown-id"),
    "change-part-lower-quantity": ("🔧️change-part", "🔧️lowers", "lowers-the-quantity-and-drops-copies"),
    "create-container": ("📦️create-container", "📦️inserts", "inserts-a-container"),
    "delete-container": ("🧹️delete-container", "🧹️removes", "removes-a-container-and-its-placements"),
    "change-container-lower-quantity": ("🛠️change-container", "🛠️lowers", "lowers-the-quantity-and-drops-copies"),
    "change-rules": ("📐️change-rules", "📐️replaces", "replaces-the-rules"),
    "move-placements": ("🚚️move-placements", "🚚️upserts", "moves-and-adds-placements"),
    "move-placements-skips-missing-copy": ("🚚️move-placements", "⚠️skips", "skips-a-missing-copy"),
    "set-placements": ("🎯️set-placements", "🎯️replaces", "replaces-the-layout"),
    "pin-placements": ("📌️pin-placements", "📌️pins", "pins-placements"),
    "unpin-placements": ("📍️unpin-placements", "📍️unpins", "unpins-a-placement"),
    "unplace-placements": ("📤️unplace-placements", "📤️removes", "takes-placements-out"),
    "replace-content": ("🔁️replace-content", "🔁️replaces", "replaces-the-document"),
}

fixtures = json.loads((subset / "🧪️tests/🧫️fixtures/🔣️.json").read_text("utf-8"))
root = subset / "🧪️tests/🧫️fixtures/🧬️mutations"
catalog = {}
for case in fixtures["cases"]:
    leaf, directory, scenario = SCENARIOS[case["name"]]
    after = oracle.apply(fixtures["base"], case["mutation"])
    assert after == case["after"], case["name"]
    files = {
        ("📸️snapshot", "⬅️before"): fixtures["base"],
        ("📸️snapshot", "➡️after"): after,
        ("🦠️mutation",): case["mutation"],
        ("🔺️diff",): oracle.delta(fixtures["base"], after),
        ("🎯️outcome",): oracle.outcome(fixtures["base"], case["mutation"], after),
    }
    for path, value in files.items():
        folder = root.joinpath(leaf, directory, *path)
        folder.mkdir(parents=True, exist_ok=True)
        (folder / "🔣️.json").write_text(json.dumps(value, separators=(",", ":"), ensure_ascii=False) + "\n", "utf-8")
    catalog.setdefault(leaf, []).append({"id": scenario, "directoryName": directory})

entry = json.loads((subset / "🔮️oracles/🔣️.json").read_text("utf-8")) if (subset / "🔮️oracles/🔣️.json").is_file() else None
kinds = ["create-part", "delete-part", "change-part", "create-container", "delete-container", "change-container", "change-rules", "move-placements", "set-placements", "pin-placements", "unpin-placements", "unplace-placements", "replace-content"]
leaves = {leaf.split("️", 1)[1]: leaf for leaf in catalog}
(subset / "🔮️oracles/🔣️.json").write_text(json.dumps({
    "$schema": "../../../../../../../../../../🧰️framework/🔨️modules/🧪️test/🧬️schema/🔣️.json",
    "schemaVersion": 2,
    "_comment": "🔮️ nest3d's second-implementation oracle of the editing algebra. The nesting solve is an inference and is not covered here.",
    "oracles": [{
        "id": "nest3d-python-independent", "ecosystem": "python", "package": "", "version": "", "capabilities": ["nest3d-1-mutate"], "comparisonProfiles": ["ordered-json-v1"], "license": "AGPL-3.0-only", "testOnly": True,
        "rationale": "A second implementation of the `s.nest.nest3d` document and its thirteen mutations in Python at `./🐍️.py`, with its own guards, cascades, sparse delta and inverse. It links nothing of the Rust crate. No third-party package models this document: packing libraries compute layouts and generic JSON patch libraries have none of these guards or cascades.",
        "kind": "verified-native-second-implementation", "engine": {"family": "none", "implementation": "in-repository second implementation", "version": "0"}, "productionReachable": False, "networkDuringExecution": False,
        "nativeSecondImplementation": {
            "format": "s.nest.nest3d",
            "noThirdPartySurvey": {"ecosystemsSearched": ["python/pypi"], "candidatesConsidered": [
                {"package": "py3dbp", "reason": "it computes a box packing; it models no document and no editing operation."},
                {"package": "jsonpatch", "reason": "a generic JSON patch library has no notion of this vocabulary's guards, cascades or canonical insertion indices."}]},
            "subjectImplementationLanguage": "rust", "secondImplementationLanguage": "python",
            "specificationSource": "../🧬️schema/📸️snapshot/🔣️.json; ../🧬️schema/🧬️mutations/🔣️.json; each ../🧬️schema/🧬️mutations/*/🧬️schema/🔣️.json",
            "fixtureCoverage": {"vectors": len(fixtures["cases"]), "capabilitiesCovered": ["nest3d-1-mutate"]},
        },
    }],
    "noOracleDecisions": [],
    "mutationCatalogs": [{
        "id": "nest3d-1-any", "capability": "nest3d-1-mutate", "standardDirectoryName": "🔖️1", "subsetDirectoryName": "✳️any", "kinds": kinds,
        "vectors": [{"mutationId": kind, "sourceMutationDirectoryName": leaves[kind], "mutationDirectoryName": leaves[kind], "scenarios": catalog[leaves[kind]]} for kind in kinds],
    }],
}, indent=2, ensure_ascii=False) + "\n", "utf-8")
