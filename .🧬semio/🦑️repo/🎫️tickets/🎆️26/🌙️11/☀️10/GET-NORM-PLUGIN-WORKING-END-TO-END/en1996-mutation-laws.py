"""🪨️ Runs every EN 1996 mutation and inverse row and the round trip of the three DSL documents through the feature's own oracle handlers, with the shared row of `en1996-shared-rows.py` added in memory while it is not in the taxonomy. Exit 1 on a red row or on zero rows."""
import collections, hashlib, importlib.util, os, pathlib, sys, tempfile, types

ROOT = next(p for p in pathlib.Path(__file__).resolve().parents if (p / "CLAUDE.md").is_file())
PLUGIN = ROOT / "✏️s/🔌️plugins/📕️norm"
TESTS = PLUGIN / "🗿️artifacts/🪨️en1996/🏅️standards/🔖️1/🪆️subsets/✳️any/🧪️tests"


def load(name, path):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


class Registry:
    """🗒️ Accepts the registrations of the adapter; the handlers are called directly."""

    def __init__(self, language):
        self.language = language

    def oracle(self, name, handler):
        return self


sys.modules["semio_repo_test"] = types.SimpleNamespace(Adapter=Registry, Outcome=collections.namedtuple("Outcome", "projection raw", defaults=(b"",)), digest=lambda data: hashlib.sha256(data).hexdigest())
rows = load("shared_rows", pathlib.Path(__file__).with_name("en1996-shared-rows.py"))
engine = load("🐍️", PLUGIN / "🔮️oracles/🏃️execution/🐍️.py")
text = rows.TAXONOMY.read_text(encoding="utf-8")
if '"kind": "change-concentrated-action"' not in text:
    text = rows.with_row(text)
handle = tempfile.NamedTemporaryFile("w", suffix=".json", delete=False, encoding="utf-8")
handle.write(text)
handle.close()
engine.TAXONOMY = (handle.name,)


class Context:
    def input_bytes(self, uri):
        scheme, path = uri.split("://", 1)
        return ((TESTS / "🧫️fixtures" if scheme == "shared" else TESTS.parent / "🖼️assets") / path).read_bytes()


case = load("mutate_en1996", TESTS / "🪨️mutate-en1996-1/🐍️.py")
subset = engine.Subset("EN 1996", case.KINDS, case.VECTORS, case.DSL_ASSET, case.ENVELOPE, schemas=case.SCHEMAS)
case.adapter()
green, red = 0, []
for prefix, handler, names in (("mutate", engine.mutate_handler, subset.vectors), ("inverse", engine.inverse_handler, subset.kinds)):
    for name in names:
        try:
            handler(subset, name)(Context())
            green += 1
        except Exception as reason:
            red.append(f"{prefix}-{name}: {type(reason).__name__}: {str(reason)[:300]}")
for asset in ("🧱️loadbearing-wall", "🏘️masonry-showcase", "❌️multi-fail-masonry"):
    subset.dsl_asset = f"asset://{asset}/{asset}/🗣️.dsl.semio"
    try:
        engine.identity_handler(subset)(Context())
        green += 1
    except Exception as reason:
        red.append(f"identity-{asset}: {type(reason).__name__}: {str(reason)[:300]}")
os.unlink(handle.name)
print("rows", green + len(red), "green", green, "red", len(red), "kinds", len(subset.kinds))
print(*red, sep="\n")
sys.exit(1 if red or not green else 0)
