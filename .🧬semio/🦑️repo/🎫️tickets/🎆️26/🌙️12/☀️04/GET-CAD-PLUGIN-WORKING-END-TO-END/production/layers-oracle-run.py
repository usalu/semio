"""Runs every oracle scenario of `📐️mutate-cad-1` in-process: the repository test host is loaded as `semio_repo_test`, the feature's example rows are expanded and fixtures resolve below `🧫️fixtures`."""
import importlib.util, json, re, sys
from pathlib import Path

ROOT = Path.cwd()
ANY = ROOT / "✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/🏅️standards/🔖️1/🪆️subsets/✳️any"
CASE = ANY / "🧪️tests/📐️mutate-cad-1"

def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module

load("semio_repo_test", ROOT / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🐍️.py")
adapter = load("cad_case", CASE / "🐍️.py").adapter()

def cells(line):
    return [cell.strip() for cell in line.strip().strip("|").split("|")]

feature = (CASE / "🥒️.feature").read_text("utf-8")
scenarios = []
for block in re.split(r"\n(?=  @id-)", feature)[1:]:
    identity = re.search(r"@id-([\w-]+)", block).group(1)
    doc = re.search(r'"""\n(.*?)\n\s*"""', block, re.S)
    steps = [line.strip() for line in block.split("\n") if re.match(r"\s*(Given|When|Then|And) ", line)]
    rows = [cells(line) for line in block.split("Examples:")[1].split("\n") if line.strip().startswith("|")] if "Examples:" in block else []
    if not rows:
        scenarios.append((identity, [{"text": text} for text in steps]))
        continue
    header = rows[0]
    for row in rows[1:]:
        values = dict(zip(header, row))
        text = doc.group(1)
        for key, value in values.items():
            text = text.replace("<%s>" % key, value)
        scenarios.append(("%s-%s" % (identity, values["id"]), [{"text": "", "docString": text}]))

class Context:
    def __init__(self, identity, steps):
        self.scenario = {"id": identity, "steps": steps}
    def input_bytes(self, uri):
        return (ANY / "🧪️tests/🧫️fixtures" / uri.split("://", 1)[1]).read_bytes()

failed = []
for identity, steps in scenarios:
    handler = adapter._handlers.get(identity + "::oracle")
    if handler is None:
        failed.append((identity, "no oracle handler"))
        continue
    try:
        handler(Context(identity, steps))
    except Exception as error:
        failed.append((identity, "%s: %s" % (type(error).__name__, str(error)[:200])))
for identity, reason in failed:
    print("FAIL", identity, reason)
print(len(scenarios) - len(failed), "of", len(scenarios), "scenarios pass;", len(adapter._handlers), "handlers")
sys.exit(1 if failed else 0)
