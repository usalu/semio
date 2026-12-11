"""🎯️ Oracle of the bounded catalog load: python-jsonschema judges the one document that is named and the poison document cannot be parsed, so the folder shows what a reader may open.

@see https://python-jsonschema.readthedocs.io/en/stable/validate/
@see ./🥒️.feature
"""
import json
import tempfile
from pathlib import Path

from jsonschema import Draft7Validator

from semio_repo_test import Adapter, Outcome

ROOT = Path(__file__).resolve().parent.parent.parent
CATALOG = ROOT / "🗂️catalog"
SCHEMA = json.loads((ROOT / "🧬️schema/🔣️.json").read_text(encoding="utf-8"))
MANIFEST = json.loads((CATALOG / "🔣️.json").read_text(encoding="utf-8"))
OBJECTS = next(category["folder"] for category in MANIFEST["categories"] if "objects" in category["folder"])


def folder(root):
    (root / OBJECTS / "tealight").mkdir(parents=True)
    (root / OBJECTS / "zzz-poison").mkdir(parents=True)
    (root / OBJECTS / "tealight" / "🔣️.json").write_bytes((CATALOG / OBJECTS / "tealight" / "🔣️.json").read_bytes())
    (root / OBJECTS / "zzz-poison" / "🔣️.json").write_text("{ this is not json", encoding="utf-8")


def parses(path):
    try:
        json.loads(path.read_text(encoding="utf-8"))
        return True
    except ValueError:
        return False


def one_asset_load(ctx):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        folder(root)
        document = json.loads((root / OBJECTS / "tealight" / "🔣️.json").read_text(encoding="utf-8"))
        return Outcome({"assets": [document["asset"]["id"]], "fullLoadFails": not parses(root / OBJECTS / "zzz-poison" / "🔣️.json")})


def export_command(ctx):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        folder(root)
        document = json.loads((root / OBJECTS / "tealight" / "🔣️.json").read_text(encoding="utf-8"))
        valid = not list(Draft7Validator({"$ref": "#/$defs/AssetDocument", "$defs": SCHEMA["$defs"]}).iter_errors(document))
        return Outcome({"asset": document["asset"]["id"], "conforms": valid})


def lazy_pass(ctx):
    with tempfile.TemporaryDirectory() as directory:
        root = Path(directory)
        folder(root)
        folders = sorted(item.name for item in (root / OBJECTS).iterdir() if (item / "🔣️.json").is_file())
        first = next(name for name in folders if parses(root / OBJECTS / name / "🔣️.json"))
        document = json.loads((root / OBJECTS / first / "🔣️.json").read_text(encoding="utf-8"))
        return Outcome({"folders": folders, "first": document["asset"]["id"]})


def adapter() -> Adapter:
    return Adapter("python").oracle("one-asset-load", one_asset_load).oracle("export-command", export_command).oracle("lazy-pass", lazy_pass)
