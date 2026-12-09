"""⏱️ Second implementation of the BIM tool latency suite: validates the scenario fixtures against their JSON schema, cross-checks them with the gesture registry and the model specs, and re-judges the results the Rust runner recorded (percentiles recomputed from the raw samples, budgets re-applied)."""

import json
import math
import os
import re
import sys
import unittest
from pathlib import Path

sys.dont_write_bytecode = True
HERE = Path(__file__).resolve().parent
GESTURES = HERE.parents[1]
ANY = HERE.parents[3]
SCENARIOS = json.loads((HERE / "🧫️fixtures/🔣️.json").read_text(encoding="utf-8"))
SCENARIO_SCHEMA = json.loads((HERE / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
RESULTS_SCHEMA = json.loads((HERE / "🧬️schema/📊️results/🔣️.json").read_text(encoding="utf-8"))
HOUSE_ASSET = json.loads((ANY / "🖼️assets/🏡️house/📸️snapshot.json").read_text(encoding="utf-8"))
REGISTRY = (GESTURES / "🦀️.rs").read_text(encoding="utf-8")


def resolve(root, reference):
    """🔗 Follows a local `#/a/b` reference."""
    node = root
    for part in reference[2:].split("/"):
        node = node[part]
    return node


def is_type(value, name):
    """🔎 Whether `value` is of the JSON type `name`."""
    if name == "object":
        return isinstance(value, dict)
    if name == "array":
        return isinstance(value, list)
    if name == "string":
        return isinstance(value, str)
    if name == "boolean":
        return isinstance(value, bool)
    if name == "integer":
        return isinstance(value, int) and not isinstance(value, bool)
    if name == "number":
        return isinstance(value, (int, float)) and not isinstance(value, bool)
    return False


def validate(value, schema, root, path="$"):
    """✅ The errors of `value` against the JSON schema subset the suite's schemas use."""
    if "$ref" in schema:
        return validate(value, resolve(root, schema["$ref"]), root, path)
    errors = []
    if "const" in schema and value != schema["const"]:
        errors.append(f"{path}: expected {schema['const']!r}")
    if "enum" in schema and value not in schema["enum"]:
        errors.append(f"{path}: {value!r} not in {schema['enum']}")
    if "oneOf" in schema:
        matching = [option for option in schema["oneOf"] if not validate(value, option, root, path)]
        if len(matching) != 1:
            errors.append(f"{path}: matches {len(matching)} of the oneOf options")
    if "type" in schema and not is_type(value, schema["type"]):
        return errors + [f"{path}: expected {schema['type']}"]
    if isinstance(value, (int, float)) and not isinstance(value, bool) and "minimum" in schema and value < schema["minimum"]:
        errors.append(f"{path}: {value} below {schema['minimum']}")
    if isinstance(value, str) and "pattern" in schema and not re.search(schema["pattern"], value):
        errors.append(f"{path}: {value!r} does not match {schema['pattern']}")
    if isinstance(value, list):
        if "minItems" in schema and len(value) < schema["minItems"]:
            errors.append(f"{path}: fewer than {schema['minItems']} items")
        if "maxItems" in schema and len(value) > schema["maxItems"]:
            errors.append(f"{path}: more than {schema['maxItems']} items")
        for index, item in enumerate(value):
            errors += validate(item, schema.get("items", {}), root, f"{path}[{index}]")
    if isinstance(value, dict):
        for key in schema.get("required", []):
            if key not in value:
                errors.append(f"{path}: missing {key}")
        if "minProperties" in schema and len(value) < schema["minProperties"]:
            errors.append(f"{path}: fewer than {schema['minProperties']} properties")
        extra = schema.get("additionalProperties", True)
        for key, item in value.items():
            if key in schema.get("properties", {}):
                errors += validate(item, schema["properties"][key], root, f"{path}.{key}")
            elif extra is False:
                errors.append(f"{path}: unexpected {key}")
            elif isinstance(extra, dict):
                errors += validate(item, extra, root, f"{path}.{key}")
    return errors


def percentile(samples, percent):
    """🎯 The nearest-rank percentile in integers: the sample at rank ceil(percent * n / 100)."""
    if not samples:
        return 0
    ordered = sorted(samples)
    rank = -(-percent * len(ordered) // 100)
    return ordered[min(max(rank, 1), len(ordered)) - 1]


def registry_utilities():
    """🛠️ The utility ids the gesture registry arms: the string patterns of the arms of `build_tool`."""
    body = REGISTRY.split("pub fn build_tool", 1)[1].split("//#endregion", 1)[0]
    return {match.group(1) for match in re.finditer(r'^\s*"([a-z][a-z-]*)"(?: if .*?)? =>', body, re.MULTILINE)}


def lattice_counts(lattice, storeys):
    """🏗️ The element counts a lattice spec implies, computed from its numbers alone."""
    rows, columns = lattice["rows"], lattice["columns"]
    horizontal, vertical = (rows + 1) * columns, (columns + 1) * rows
    windows = min(lattice["windowsPerStorey"], -(-horizontal // lattice["windowEvery"]))
    doors = min(lattice["doorsPerStorey"], -(-vertical // lattice["doorEvery"]))
    step = lattice["columnEvery"]
    return {
        "storeys": storeys,
        "walls": storeys * (horizontal + vertical),
        "openings": storeys * (windows + doors),
        "columns": storeys * len(range(0, rows + 1, step)) * len(range(0, columns + 1, step)),
        "beams": storeys * min(lattice["beamsPerStorey"], columns),
        "slabs": storeys,
        "curtain_walls": storeys * lattice["curtainWallsPerStorey"],
        "components": storeys * lattice["componentsPerStorey"],
        "spaces": storeys * lattice["spacesPerStorey"],
        "grids": rows + columns + 2,
    }


def house_counts(spec):
    """🏠️ The element counts of the house model, read from the asset JSON and the spec's extras."""
    counts = {key: len(HOUSE_ASSET[key]) for key in ("storeys", "walls", "openings", "columns", "beams", "slabs", "curtain_walls", "components", "spaces", "grids")}
    counts["beams"] += len(spec["extras"]["beams"])
    counts["curtain_walls"] += len(spec["extras"]["curtainWalls"])
    return counts


def judge(results):
    """⚖️ The violations of `results` against its own budget."""
    budget, found = results["budget"], []
    runs = results["runs"]
    for run in runs:
        label = f"{run['model']}/{run['tool']}"
        stats = run["stats"]
        checks = [("move p95", stats["moveP95Micros"], "perMoveP95Ms"), ("move max", stats["moveMaxMicros"], "perMoveMaxMs"), ("first move", run["firstMicros"], "firstMoveMaxMs")]
        if stats["commits"] > 0:
            checks.append(("commit p95", stats["commitP95Micros"], "commitP95Ms"))
        for rule, micros, key in checks:
            if micros / 1000 > budget[key]:
                found.append(f"{label}: {rule} {micros / 1000:.2f} ms exceeds {budget[key]} ms")
        if isinstance(run["expectEdits"], int) and run["expectEdits"] != run["edits"]:
            found.append(f"{label}: scenario drift, expected {run['expectEdits']} edits, observed {run['edits']}")
        if run["truncated"]:
            found.append(f"{label}: truncated by the tool time cap")
    by_tool = {(run["model"], run["tool"]): run for run in runs}
    for (model, tool), small in by_tool.items():
        large = by_tool.get(("large", tool))
        if model != "house" or large is None:
            continue
        allowed = max(small["stats"]["moveP50Micros"] / 1000 * budget["scalingFactor"], budget["scalingFloorMs"])
        if large["stats"]["moveP50Micros"] / 1000 > allowed:
            found.append(f"scaling/{tool}: large median {large['stats']['moveP50Micros'] / 1000:.2f} ms exceeds {allowed:.2f} ms")
    return found


def results_path():
    """📂 Where the Rust runner left its results, or none."""
    explicit = os.environ.get("SEMIO_BIM_LATENCY_RESULTS")
    if explicit:
        return Path(explicit)
    artifacts = os.environ.get("SEMIO_TEST_ARTIFACT_DIR")
    return Path(artifacts) / "bim-tool-latency" / "results.json" if artifacts else None


class ScenarioContracts(unittest.TestCase):
    """📋 The fixtures are schema-valid and agree with the registry, the models and the budgets."""

    def test_fixtures_validate_against_their_schema(self):
        self.assertEqual(validate(SCENARIOS, SCENARIO_SCHEMA, SCENARIO_SCHEMA), [])

    def test_every_registry_utility_has_a_scenario(self):
        armed = registry_utilities()
        self.assertGreaterEqual(len(armed), 40)
        scripted = {scenario["utility"] for scenario in SCENARIOS["scenarios"]}
        self.assertEqual(sorted(armed - scripted), [], "tools of the registry without a scripted interaction")
        self.assertEqual(sorted(scripted - armed), [], "scripted tools the registry does not arm")

    def test_scenario_ids_are_unique_and_steps_are_complete(self):
        ids = [scenario["id"] for scenario in SCENARIOS["scenarios"]]
        self.assertEqual(len(ids), len(set(ids)))
        needs = {"press": ["at"], "release": ["at"], "click": ["at"], "double": ["at"], "hover": ["from", "to"], "type": ["value"], "submit": ["value"], "finish": [], "escape": []}
        for scenario in SCENARIOS["scenarios"]:
            self.assertTrue(any(step.get("commit") for step in scenario["steps"]), f"{scenario['id']} has no commit step")
            for step in scenario["steps"]:
                for field in needs[step["op"]]:
                    self.assertIn(field, step, f"{scenario['id']}: {step['op']} needs {field}")

    def test_every_anchor_a_step_names_is_defined_by_both_models(self):
        houses, larges = SCENARIOS["models"]["house"]["anchors"], SCENARIOS["models"]["large"]["anchors"]
        self.assertEqual(sorted(houses), sorted(larges))
        for scenario in SCENARIOS["scenarios"]:
            for step in scenario["steps"]:
                for field in ("at", "from", "to"):
                    if field in step:
                        self.assertIn(step[field], houses, f"{scenario['id']}: anchor {step[field]}")

    def test_the_prototype_budget_is_looser_than_the_interactive_one(self):
        interactive, prototype = SCENARIOS["budgets"]["interactive"], SCENARIOS["budgets"]["prototype"]
        for key in ("perMoveP95Ms", "perMoveMaxMs", "firstMoveMaxMs", "commitP95Ms", "scalingFactor", "scalingFloorMs"):
            self.assertGreaterEqual(prototype[key], interactive[key], key)
        self.assertLessEqual(interactive["perMoveP95Ms"], 4)
        self.assertLessEqual(interactive["commitP95Ms"], 16)

    def test_the_large_lattice_is_a_twenty_storey_tower_of_the_house_lattice(self):
        counts = lattice_counts(SCENARIOS["models"]["large"]["lattice"], 20)
        self.assertEqual(counts["walls"], 20 * 511)
        self.assertEqual(counts["openings"], 20 * 80)
        self.assertEqual(counts["grids"], 33)


@unittest.skipUnless(results_path() and results_path().exists(), "no latency results recorded: run the Rust runner with SEMIO_TEST_ARTIFACT_DIR set")
class RecordedResults(unittest.TestCase):
    """📊 The recorded results are schema-valid, internally consistent and, last, inside the budget."""

    @classmethod
    def setUpClass(cls):
        cls.results = json.loads(results_path().read_text(encoding="utf-8"))

    def test_results_validate_against_their_schema(self):
        self.assertEqual(validate(self.results, RESULTS_SCHEMA, RESULTS_SCHEMA), [])

    def test_recorded_stats_equal_the_recomputed_ones(self):
        for run in self.results["runs"]:
            moves = [a + b for a, b in zip(run["moveDispatchMicros"], run["moveRenderMicros"])]
            commits = [a + b for a, b in zip(run["commitDispatchMicros"], run["commitRenderMicros"])]
            self.assertEqual(len(run["moveDispatchMicros"]), len(run["moveRenderMicros"]))
            self.assertEqual(len(run["commitDispatchMicros"]), len(run["commitRenderMicros"]))
            expected = {"moves": len(moves), "moveP50Micros": percentile(moves, 50), "moveP95Micros": percentile(moves, 95), "moveMaxMicros": max(moves, default=0), "commits": len(commits), "commitP95Micros": percentile(commits, 95), "commitMaxMicros": max(commits, default=0)}
            self.assertEqual(run["stats"], expected, f"{run['model']}/{run['tool']}")

    def test_every_replayed_move_count_is_the_scripted_one(self):
        scripted = {scenario["id"]: scenario for scenario in SCENARIOS["scenarios"]}
        moves = self.results["environment"]["moves"]
        for run in self.results["runs"]:
            steps = scripted[run["tool"]]["steps"]
            expected = sum(step.get("moves", moves) for step in steps if step["op"] == "hover") + sum(len(step["value"]) for step in steps if step["op"] == "type") - 1
            self.assertLessEqual(run["stats"]["moves"], expected, f"{run['model']}/{run['tool']}")
            if not run["truncated"]:
                self.assertEqual(run["stats"]["moves"], expected, f"{run['model']}/{run['tool']}")

    def test_models_hold_the_counts_their_specs_imply(self):
        models = self.results["models"]
        if "house" in models:
            self.assertEqual(models["house"]["counts"], house_counts(SCENARIOS["models"]["house"]))
        if "large" in models:
            self.assertEqual(models["large"]["counts"], lattice_counts(SCENARIOS["models"]["large"]["lattice"], self.results["environment"]["storeys"]))

    def test_the_recorded_budget_is_the_budget_of_the_scenarios(self):
        declared = SCENARIOS["budgets"][self.results["profile"]]
        self.assertEqual(self.results["budget"], {key: declared[key] for key in self.results["budget"]})

    def test_results_meet_the_budget(self):
        violations = judge(self.results)
        self.assertEqual(violations, [], f"{len(violations)} latency violations:\n" + "\n".join(violations))


if __name__ == "__main__":
    unittest.main(verbosity=2)
