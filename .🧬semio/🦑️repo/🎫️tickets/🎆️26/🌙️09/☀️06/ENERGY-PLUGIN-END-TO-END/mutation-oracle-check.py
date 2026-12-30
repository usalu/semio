"""🧪️ Runs the authored independent mutation and carrier cases without the native runner."""

import importlib.util
import json
import re
import sys
from pathlib import Path


def load(name, file):
    module_spec = importlib.util.spec_from_file_location(name, file)
    module = importlib.util.module_from_spec(module_spec)
    sys.modules[name] = module
    module_spec.loader.exec_module(module)
    return module


def read(folder, leaf):
    return json.loads((folder / leaf / "🔣️.json").read_text(encoding="utf-8"))


def test_group(model, module):
    for scenario, uri in module.VECTOR_ROOTS.items():
        folder = model / "🧪️tests/🧫️fixtures" / uri.removeprefix("shared://")
        before = read(folder, "📸️snapshot/⬅️before")
        kind, payload = vocabulary.unwrap(read(folder, "🦠️mutation"))
        dispatch = next(key for key in module.VOCABULARY if vocabulary.wire_tag(key) == kind)
        after, outcome = module.VOCABULARY[dispatch](before, payload)
        assert (after, outcome) == (read(folder, "📸️snapshot/➡️after"), read(folder, "🎯️outcome")), scenario
        restored = after
        for operation, inverse in module.EXTRA_INVERT[dispatch](before, payload):
            restored, status = module.VOCABULARY[operation](restored, inverse)
            assert status["status"] == "applied", scenario
        assert restored == before, scenario


model = Path(sys.argv[1])
feature = model / "🧪️tests/🏛️mutate-energy-model-1"
vocabulary = load("mutate_energy_model_1_mutation_vocabulary", feature / "🧱️mutation-vocabulary/🐍️.py")
for group in ("🌬️air-design", "🌧️portable-weather", "🪟️compound"):
    test_group(model, load(group, feature / group / "🐍️.py"))

adapter = (feature / "🐍️.py").read_text(encoding="utf-8")
carrier = adapter.split("# region 🔖️TextCarrier", 1)[1].split("# endregion 🔖️TextCarrier", 1)[0]
namespace = {"re": re, "json": json}
exec(compile(carrier, str(feature / "🐍️.py"), "exec"), namespace)
assets = sorted((model / "🖼️assets").glob("*/🗣️.dsl.semio"))
assert assets
for asset in assets:
    source = asset.read_text(encoding="utf-8")
    document = namespace["read_carrier"](source)
    assert document["model"]["air_system_designs"] == [], asset
    assert document["portableWeather"] is None, asset
    assert namespace["same_tokens"](source, namespace["print_carrier"](document)), asset

print(f"Verified six independent mutation cases and {len(assets)} model carriers")
