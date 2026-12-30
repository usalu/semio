"""🐍️ Runs every scenario of the VDI 3805 Python oracle by loading its adapter directly; `--edits-off` clears the declared edit rules first, `--engine=<folder>` reads the shared engine from another folder."""
import importlib.util
import pathlib
import sys

NORM = next(path for path in pathlib.Path(__file__).resolve().parents if (path / "✏️s").is_dir()) / "✏️s/🔌️plugins/📕️norm"
ANY = NORM / "🗿️artifacts/🏭️vdi3805/🏅️standards/🔖️1/🪆️subsets/✳️any"
HOST = NORM.parents[2] / "🧰️framework/🛍️products/🦑️repo/🔨️modules/🧪️test/🖥️host/🐍️.py"
ROOTS = {"shared://": ANY / "🧪️tests/🧫️fixtures", "asset://": ANY / "🖼️assets"}


def load(name, path):
    """📦️ One module from its file, registered under `name`."""
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    sys.modules[name] = module
    spec.loader.exec_module(module)
    return module


class Context:
    """📥️ The committed inputs by URI."""

    def input_bytes(self, uri):
        """📖️ The bytes behind `uri`."""
        scheme = next(scheme for scheme in ROOTS if uri.startswith(scheme))
        return (ROOTS[scheme] / uri.removeprefix(scheme)).read_bytes()


load("semio_repo_test", HOST)
ENGINE = next((pathlib.Path(argument.removeprefix("--engine=")) for argument in sys.argv if argument.startswith("--engine=")), NORM / "🔮️oracles/🏃️execution")
load("🐍️", ENGINE / "🐍️.py")
adapter = load("vdi3805_adapter", ANY / "🧪️tests/🏭️mutate-vdi3805-1/🐍️.py").adapter()
if "--edits-off" in sys.argv:
    sys.modules["semio_norm_vocabulary_verbs"].declare_kinds([])
handlers = next(value for value in vars(adapter).values() if isinstance(value, dict) and "identity-round-trip" in str(list(value)))
failed = 0
for scenario, handler in handlers.items():
    try:
        handler(Context())
    except Exception as error:
        failed += 1
        print("FAIL", scenario, type(error).__name__, str(error)[:300])
print(len(handlers), "scenarios,", failed, "failed")
