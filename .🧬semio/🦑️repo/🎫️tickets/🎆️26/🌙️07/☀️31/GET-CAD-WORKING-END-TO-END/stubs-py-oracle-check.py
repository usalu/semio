"""Runs the Python reference's handlers over every committed vector with a stub of the repository test host, so the oracle is exercised without the Rust runner."""
import importlib.util
import json
import pathlib
import re
import sys
import types

SUBSET = pathlib.Path("/Users/ueli/Documents/semio/✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any")
CASE = SUBSET / "🧪️tests/📐️mutate-cad-1"


class Outcome:
    def __init__(self, payload, raw=None):
        self.payload, self.raw = payload, raw


class Adapter:
    def __init__(self, name):
        self.handlers = {}

    def oracle(self, scenario, handler):
        self.handlers[scenario] = handler
        return self

    subject = oracle


stub = types.ModuleType("semio_repo_test")
stub.Adapter, stub.Outcome = Adapter, Outcome
sys.modules["semio_repo_test"] = stub
spec = importlib.util.spec_from_file_location("cad_oracle", CASE / "🐍️.py")
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)
adapter = oracle.adapter()


class Ctx:
    def __init__(self, doc):
        self.scenario = {"id": "x", "steps": [{"docString": json.dumps(doc), "text": ""}]}

    def input_bytes(self, uri):
        return (SUBSET / "🧪️tests/🧫️fixtures" / uri.replace("shared://", "")).read_bytes()


feature = (CASE / "🥒️.feature").read_text(encoding="utf8")
checked = 0
for block in re.split(r"\n  (?=@id-)", feature)[1:]:
    tag = block.split("\n", 1)[0].strip()
    doc_match = re.search(r'"""\n(.*?)\n\s*"""', block, re.S)
    if not doc_match or "Examples:" not in block:
        continue
    template = doc_match.group(1)
    table = block.split("Examples:", 1)[1].strip().splitlines()
    header = [cell.strip() for cell in table[0].strip().strip("|").split("|")]
    for row in table[1:]:
        cells = [cell.strip() for cell in row.strip().strip("|").split("|")]
        values = dict(zip(header, cells))
        text = template
        for key, value in values.items():
            text = text.replace("<%s>" % key, value)
        scenario = tag[4:] + "-" + values["id"]
        handler = adapter.handlers[scenario]
        handler(Ctx(json.loads(text)))
        checked += 1
print("python oracle replayed", checked, "scenarios; registered", len(adapter.handlers))
