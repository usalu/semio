"""🔎 Check DIN 18599 mutation vectors under the required nullable element projection."""
from pathlib import Path
import importlib.util
import json
import runpy
import sys

ticket = Path(__file__).parent
engine = runpy.run_path(str(ticket / "en1997-interface-recovery-oracle.py"))["engine"]
sys.modules["🐍️"] = engine

class Captured:
    def __init__(self, _): self.handlers = {}
    def oracle(self, name, handler): self.handlers[name] = handler; return self

engine.Adapter = Captured
path = next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599").glob("**/⚡️mutate-din18599-1/🐍️.py"))
spec = importlib.util.spec_from_file_location("din18599_recovery", path)
family = importlib.util.module_from_spec(spec)
spec.loader.exec_module(family)
adapter = family.adapter()

class Context:
    def __init__(self, project): self.project = project
    def input_bytes(self, uri):
        value = (path.parents[2] / "🧪️tests/🧫️fixtures/🧬️mutations" / uri.removeprefix("shared://🧬️mutations/")).read_bytes()
        if self.project and (uri.endswith(".before.json") or uri.endswith(".after.json")):
            document = json.loads(value)
            for element in document.get("elements", []): element.setdefault("transparentAreaRatio", None)
            return json.dumps(document).encode()
        return value

for project in [False, True]:
    failures = []
    for name, handler in adapter.handlers.items():
        if name == "identity-round-trip": continue
        try: handler(Context(project))
        except Exception as error: failures.append((name, str(error).splitlines()[0] if str(error) else type(error).__name__))
    print("normalized" if project else "committed", "handlers", len(adapter.handlers) - 1, "failures", len(failures))
    for failure in failures[:10]: print(*failure, sep=": ")
