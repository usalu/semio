"""🧪️ Runs every scenario of the energy mutation oracle (`🏛️mutate-energy-model-1/🐍️.py`) on the committed vectors, without the Rust subject."""

import importlib.util
import json
import re
import sys
import types
from pathlib import Path

ANY = Path(__file__).resolve().parents[7] / "✏️s/🔌️plugins/🔋️energy/🗿️artifacts/🔋️model/🏅️standards/🔖️1/🪆️subsets/✳️any"
CASE = ANY / "🧪️tests/🏛️mutate-energy-model-1"
ROOTS = {"shared://": ANY / "🧪️tests/🧫️fixtures", "asset://": ANY / "🖼️assets"}


def resolve(uri):
    scheme = next(s for s in ROOTS if uri.startswith(s))
    return ROOTS[scheme] / uri[len(scheme):]


class Adapter:
    def __init__(self, name):
        self.handlers = {}

    def oracle(self, scenario, handler):
        self.handlers[scenario] = handler
        return self


class Context:
    def input_bytes(self, uri):
        return resolve(uri).read_bytes()

    def step_input_uris(self):
        return ["asset://🎬️demo/🗣️.dsl.semio"]


host = types.ModuleType("semio_repo_test")
host.Adapter, host.Context, host.Outcome = Adapter, Context, lambda **fields: fields
sys.modules["semio_repo_test"] = host
spec = importlib.util.spec_from_file_location("energy_oracle", CASE / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)

catalog = json.loads((ANY / "🔮️oracles/🔣️.json").read_text("utf-8"))["mutationCatalogs"][0]
feature = (CASE / "🥒️.feature").read_text("utf-8")
rows = {m[0]: (m[1], m[2]) for m in re.findall(r"^\s*\| (\S+) \| (\S+) \| (\S+) \|$", feature, re.M) if m[0] != "id"}
problems = []
kinds, known = catalog["kinds"], set(oracle.VOCABULARY)
problems += [f"catalog kind without python implementation: {k}" for k in kinds if k not in known]
problems += [f"python kind missing from catalog: {k}" for k in sorted(known - set(kinds))]
problems += [f"duplicate catalog kind: {k}" for k in sorted({k for k in kinds if kinds.count(k) > 1})]
problems += [f"feature row without python vector: {k}" for k in sorted(set(rows) - set(oracle.VECTOR_ROOTS))]
problems += [f"python vector without feature row: {k}" for k in sorted(set(oracle.VECTOR_ROOTS) - set(rows))]
problems += [f"feature row differs from python root: {k}" for k, (d, f) in rows.items() if oracle.VECTOR_ROOTS.get(k) not in (None, f"shared://🧬️mutations/{d}/{f}")]

adapter = oracle.adapter()
context = Context()
failures, exercised = [], set()
for scenario, root in oracle.VECTOR_ROOTS.items():
    try:
        wire = json.loads(context.input_bytes(f"{root}/🦠️mutation/🔣️.json"))
        exercised.add(oracle._kind_of(scenario, wire)[0])
    except Exception as error:
        failures.append((scenario, f"{type(error).__name__}: {str(error)[:300]}"))
for scenario, handler in adapter.handlers.items():
    try:
        handler(context)
    except Exception as error:
        failures.append((scenario, f"{type(error).__name__}: {str(error)[:300]}"))
problems += [f"catalog kind without any vector: {k}" for k in kinds if k not in exercised]

print(f"catalog kinds {len(kinds)}, python kinds {len(known)}, vectors {len(oracle.VECTOR_ROOTS)}, handlers {len(adapter.handlers)}, failed {len(failures)}, coverage problems {len(problems)}")
for line in problems:
    print("COVERAGE", line)
for scenario, error in failures:
    print("FAIL", scenario, error)
sys.exit(1 if failures or problems else 0)
