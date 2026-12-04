"""📦 Provision and authenticate the pinned, ticket-local test schema engine."""
from pathlib import Path
import subprocess
import sys
import tempfile

VERSION = "6.0.2"
GENERATED = Path(__file__).resolve().parent / "🗑️generated"
TARGET = GENERATED / f"xlsx-schema-lxml-{VERSION}"


def load_lxml(target=TARGET):
    """🔒 Load only the exact pinned local package and its native extension."""
    target = target.resolve()
    if not target.is_dir():
        raise RuntimeError(f"missing ticket-local lxml {VERSION}; run xlsx_schema_runtime.py --setup")
    sys.path.insert(0, str(target))
    try:
        import lxml
        from lxml import etree
    except ImportError as error:
        raise RuntimeError(f"invalid ticket-local lxml {VERSION}: {target}") from error
    for module in (lxml, etree):
        if not Path(module.__file__).resolve().is_relative_to(target):
            raise RuntimeError(f"schema dependency loaded outside its pinned target: {module.__file__}")
    version = getattr(lxml, "__version__", None)
    native_version = getattr(etree, "LXML_VERSION", ())
    if version != VERSION or native_version[:3] != tuple(map(int, VERSION.split("."))):
        raise RuntimeError(f"schema dependency versions {version}/{native_version} do not match {VERSION}")
    return etree


def setup():
    """🏗️ Install a wheel once under a managed uv grant, then publish the verified directory."""
    GENERATED.mkdir(parents=True, exist_ok=True)
    if TARGET.exists():
        load_lxml()
        return
    with tempfile.TemporaryDirectory(prefix="schema-lxml-", dir=GENERATED) as workspace:
        candidate = Path(workspace) / "package"
        subprocess.run(["repo", "tools", "exec", "--light", "uv", "--", "pip", "install", "--python", sys.executable, "--no-deps", "--only-binary=:all:", "--target", str(candidate), f"lxml=={VERSION}"], check=True)
        load_lxml(candidate)
        try:
            candidate.rename(TARGET)
        except FileExistsError as error:
            raise RuntimeError("schema dependency was installed concurrently; retry validation") from error


if __name__ == "__main__":
    if sys.argv[1:] != ["--setup"]:
        raise SystemExit("Use --setup to install the pinned test dependency.")
    setup()
    print(f"Pinned test schema dependency ready: {TARGET}")
