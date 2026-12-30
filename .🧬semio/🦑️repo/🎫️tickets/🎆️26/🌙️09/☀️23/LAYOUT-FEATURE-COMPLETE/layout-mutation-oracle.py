"""🧾️ Exercises every registered differential Layout scenario using the committed fixtures."""
import importlib.util
import json
from pathlib import Path
import sys

owner = Path("✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any")
host = Path("🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🐍️.py")

def load(name, file):
    spec = importlib.util.spec_from_file_location(name, file)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module

load("semio_repo_test", host)
oracle = load("layout_conformance_oracle", owner / "🧪️tests/📐️mutate-layout-1/🐍️.py")

class Fixtures:
    def input_bytes(self, uri):
        if not uri.startswith("shared://🧬️mutations/"):
            raise ValueError(f"Unexpected fixture {uri}")
        return (owner / "🧪️tests/🧫️fixtures" / uri.removeprefix("shared://")).read_bytes()

fixtures = Fixtures()
executed = 0
for kind in oracle.VECTORS:
    for factory in (oracle._mutate_for, oracle._inverse_for):
        result = factory(kind)(fixtures)
        if not result.raw:
            raise AssertionError(f"{kind} produced no verified document")
        executed += 1
print(json.dumps({"mutations": len(oracle.VECTORS), "differentialOracleResults": executed}))
