"""🔮️ What the Python adapters of the blockers cases share: the registered oracle `jsonschema-repo-blockers` (🔮️oracles/🐍️.py) loaded by path and its answers projected into the shape the subjects project.

@see ../../../🔮️oracles/🔣️.json
"""

import importlib.util
from functools import lru_cache
from pathlib import Path

from semio_repo_test import Outcome

MODULE = Path(__file__).resolve().parents[3]


@lru_cache(maxsize=None)
def oracle():
    """🔌️ The oracle script of the module, loaded once under a stable name."""
    spec = importlib.util.spec_from_file_location("semio_repo_blockers_oracle", MODULE / "🔮️oracles" / "🐍️.py")
    loaded = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(loaded)
    return loaded


@lru_cache(maxsize=None)
def expected():
    """🔬️ The answers of the independent model, judged by `jsonschema`; a problem fails the case."""
    answers = oracle().build()
    problems = oracle().conform(answers)
    if problems:
        raise AssertionError("\n".join(problems))
    return answers


def answered(identifier):
    """🗂️ The answers of one scenario of the scenarios fixture."""
    return next(item for item in expected()["scenarios"] if item["id"] == identifier)


def fingerprints(ctx):
    """🔑️ Normalized tokens, fingerprints and Jaccard indices of the vectors."""
    return Outcome({"fingerprints": expected()["fingerprints"], "similarity": expected()["similarity"]})


def dedupe(ctx):
    """🗃️ Step outcomes and listings of the dedupe script."""
    found = answered("dedupe")
    return Outcome({"steps": found["steps"], "queries": found["queries"]})


def ranking(ctx):
    """🏅️ Step outcomes, every row and the listings of the ranking script."""
    found = answered("ranking")
    return Outcome({"steps": found["steps"], "rows": found["rows"], "queries": found["queries"]})


def lifecycle(ctx):
    """⚖️ Step outcomes and listings of the lifecycle script."""
    found = answered("lifecycle")
    return Outcome({"steps": found["steps"], "queries": found["queries"]})


def replay(ctx):
    """🛡️ Step outcomes, rows and the lines the replay refuses."""
    found = answered("replay")
    return Outcome({"steps": found["steps"], "rows": found["rows"], "warnings": found["warnings"]})


def events_and_rows(ctx):
    """🧾️ The events every origin wrote and the rows, per scenario."""
    return Outcome({"scenarios": [{"id": identifier, "events": answered(identifier)["events"], "rows": answered(identifier)["rows"]} for identifier in ("dedupe", "ranking", "lifecycle", "replay")]})


def payload_cases(ctx):
    """📐️ The validity `jsonschema` assigns to every payload case."""
    cases = oracle().json.loads(oracle().SCENARIOS.read_text(encoding="utf8"))["schemaCases"]
    return Outcome({"cases": [{"def": case["def"], "accepted": oracle().validator(case["def"]).is_valid(case["value"])} for case in cases]})


def tables(ctx):
    """🗣️ The table of every query of the table script, in its language or refused."""
    return Outcome({"tables": expected()["tables"]})
