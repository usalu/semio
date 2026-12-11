"""🧪 Exercise EN 1993 case mutation vectors against the independent vocabulary."""
from pathlib import Path
import importlib.util
import runpy
import sys

engine = runpy.run_path(str(Path(__file__).with_name("en1997-interface-recovery-oracle.py")))["engine"]
sys.modules["🐍️"] = engine

class Captured:
    def __init__(self, _): self.handlers = {}
    def oracle(self, name, handler): self.handlers[name] = handler; return self

engine.Adapter = Captured
path = next(Path("✏️s/🔌️plugins/📕️norm/🗿️artifacts/🔩️en1993").glob("**/🔩️mutate-en1993-1/🐍️.py"))
spec = importlib.util.spec_from_file_location("en1993_case_oracle", path)
family = importlib.util.module_from_spec(spec)
spec.loader.exec_module(family)
adapter = family.adapter()

class Context:
    def input_bytes(self, uri):
        return (path.parents[2] / "🧪️tests/🧫️fixtures/🧬️mutations" / uri.removeprefix("shared://🧬️mutations/")).read_bytes()

kinds = ("insert-case", "remove-case", "change-case-number", "change-case-text", "change-case-label-en", "change-case-label-de", "change-case-entry-id")
handlers = [(name, handler) for name, handler in adapter.handlers.items() if any(name.removeprefix("mutate-").removeprefix("inverse-") == kind or name.removeprefix("mutate-").removeprefix("inverse-").startswith(kind + "-") for kind in kinds)]
assert handlers
for name, handler in handlers:
    try: handler(Context())
    except Exception as error: raise AssertionError(name) from error
print(len(handlers), "case mutation and inverse fixture handlers passed")
