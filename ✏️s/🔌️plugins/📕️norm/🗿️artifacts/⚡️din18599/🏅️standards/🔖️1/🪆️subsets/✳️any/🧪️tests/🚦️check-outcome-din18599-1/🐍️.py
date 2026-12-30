"""🐍️ DIN V 18599 check outcome, oracle role: status and utilisation of a check from the independent energy balance `../../🔮️oracles/⚖️compliance/🐍️.py`; fail above a utilisation of 1, pass up to it once the registry holds the statutory numbers as verified, unverified until then."""

import functools
import json
import pathlib
import subprocess
import sys

HERE = pathlib.Path(__file__).resolve().parent
ORACLE = str(HERE.parents[1] / "🔮️oracles" / "⚖️compliance" / "🐍️.py")
STATED = "/0️⃣️stated-zeros/"


def _layer():
    import importlib.util

    path = next(parent / "🔮️oracles" / "🥒️steps" / "🐍️.py" for parent in HERE.parents if (parent / "🔮️oracles" / "🥒️steps" / "🐍️.py").is_file())
    spec = importlib.util.spec_from_file_location("norm_steps", path)
    module = importlib.util.module_from_spec(spec)
    sys.modules["norm_steps"] = module
    spec.loader.exec_module(module)
    return module


def printed(*arguments):
    return json.loads(subprocess.run([sys.executable, "-B", "-I", ORACLE, *arguments], capture_output=True, text=True, encoding="utf8", check=True).stdout)


def outcomes(path):
    return {check: tuple(outcome) for check, outcome in printed("--zeros" if STATED in str(path) else "--transmission", str(path)).items()}


def adapter():
    steps = _layer()
    outcome = functools.lru_cache(maxsize=None)(lambda path: outcomes(path))

    return steps.norm_adapter(steps.Binding(oracle_check=lambda fixture, check: steps.check_outcome(outcome(fixture), check)))
