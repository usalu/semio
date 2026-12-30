"""🐍️ Runs the independent Python side of the ISO 16757 mutation comparison for every row of the feature's two outlines. Usage: python <script>."""
import hashlib
import importlib.util
from pathlib import Path
import re
import sys
import types

root = next(parent for parent in Path(__file__).resolve().parents if (parent / "CLAUDE.md").exists())
plugin = root / "✏️s/🔌️plugins/📕️norm"
subset = next((plugin / "🗿️artifacts/📇️iso16757").glob("🏅*/🔖*/🪆*/✳*"))


class Outcome:
    def __init__(self, projection, raw=None):
        self.projection, self.raw = projection, raw


class Adapter:
    def __init__(self, language):
        self.oracles = {}

    def oracle(self, scenario, handler):
        self.oracles[scenario] = handler
        return self


class Context:
    def input_bytes(self, uri):
        scheme, path = uri.split("://")
        return ({"shared": subset / "🧪️tests/🧫️fixtures", "asset": subset / "🖼️assets"}[scheme] / path).read_bytes()

    def __getattr__(self, name):
        raise AttributeError("the runner has no context member %r" % name)


def load(alias, path):
    spec = importlib.util.spec_from_file_location(alias, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[alias] = module
    spec.loader.exec_module(module)
    return module


host = types.ModuleType("semio_repo_test")
host.Adapter, host.Outcome, host.digest = Adapter, Outcome, lambda data: hashlib.sha256(data).hexdigest()
sys.modules["semio_repo_test"] = host
load("🐍️", plugin / "🔮️oracles/🏃️execution/🐍️.py")
case = subset / "🧪️tests/📇️mutate-iso16757-1"
handlers = load("case", case / "🐍️.py").adapter().oracles
rows = []
for block in (case / "🥒️.feature").read_text().split("Scenario Outline:")[1:]:
    prefix = "inverse-" if "Undoing" in block.split("\n")[0] else "mutate-"
    rows += [prefix + name for name in re.findall(r"^\s*\|\s*([a-z0-9-]+)\s*\|", block, re.M) if name != "id"]
rows.append("identity-round-trip")
failed = 0
for row in rows:
    try:
        handlers[row](Context())
    except Exception as error:
        failed += 1
        print("FAIL", row, repr(error)[:600])
print("%d of %d rows pass; unregistered: %s; registered without a row: %s" % (len(rows) - failed, len(rows), sorted(set(rows) - set(handlers)), sorted(set(handlers) - set(rows))))
sys.exit(bool(failed))
