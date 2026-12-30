"""⛰️ EN 1997 slip circle and extruded slip body in layered ground, oracle role: the independent scipy integral (`../../🔮️oracles/⛰️layered-slip-body/🐍️.py`) answers every case of the committed case file through the shared norm step layer; the quantities are `plane`, `gain` and `extruded`."""

import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
FIXTURE = HERE.parent / "🧫️fixtures" / "⛰️layered-slip-body" / "🔣️.json"


def _layer():
    import importlib.util

    path = next(parent / "🔮️oracles" / "🥒️steps" / "🐍️.py" for parent in HERE.parents if (parent / "🔮️oracles" / "🥒️steps" / "🐍️.py").is_file())
    spec = importlib.util.spec_from_file_location("norm_steps", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["norm_steps"] = module
    spec.loader.exec_module(module)
    return module


def adapter():
    steps = _layer()
    script = str(HERE.parents[1] / "🔮️oracles" / "⛰️layered-slip-body" / "🐍️.py")
    answers = {}

    def oracle_vector(example, quantity):
        if not answers:
            answers.update(steps.run_oracle(script, [str(FIXTURE)]))
        return answers[example][quantity]

    return steps.norm_adapter(steps.Binding(oracle_vector=oracle_vector))
