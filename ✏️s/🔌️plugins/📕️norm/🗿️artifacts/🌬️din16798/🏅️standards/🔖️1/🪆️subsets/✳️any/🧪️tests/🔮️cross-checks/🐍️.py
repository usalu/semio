"""🧮️ DIN EN 16798-1 cross-checks, oracle role: the blessed quantity of a vector `<section>/<id>` that the third-party oracle `🔮️oracles/🌐️cross-checks/🐍️.py` wrote to `🧫️fixtures/🔮️cross-checks/🔣️.json`."""

import importlib.util
import json
import pathlib
import sys

HERE = pathlib.Path(__file__).resolve().parent
VECTORS = HERE.parent / "🧫️fixtures" / "🔮️cross-checks" / "🔣️.json"


def _layer():
    path = next(parent / "🔮️oracles" / "🥒️steps" / "🐍️.py" for parent in HERE.parents if (parent / "🔮️oracles" / "🥒️steps" / "🐍️.py").is_file())
    spec = importlib.util.spec_from_file_location("norm_steps", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["norm_steps"] = module
    spec.loader.exec_module(module)
    return module


def adapter():
    steps = _layer()
    document = json.loads(VECTORS.read_text(encoding="utf8"))
    return steps.norm_adapter(steps.Binding(oracle_vector=lambda vector, quantity: steps.dig(steps.section_row(document, vector), quantity)))
