"""🔬 Strict whole-file IfcOpenShell audit; output is one JSON object."""
import argparse
import contextlib
import hashlib
import json
import pathlib
import sys
import traceback

parser = argparse.ArgumentParser()
parser.add_argument("fixture", type=pathlib.Path)
parser.add_argument("package_dir", type=pathlib.Path)
args = parser.parse_args()
result = {"fixture": str(args.fixture), "package_dir": str(args.package_dir), "strict_whole_file": "not-evaluated", "express_rules_requested": True}
try:
    raw = args.fixture.read_bytes()
    result["sha256"] = hashlib.sha256(raw).hexdigest()
    result["bytes"] = len(raw)
    sys.path.insert(0, str(args.package_dir.resolve()))
    import ifcopenshell
    import ifcopenshell.validate
    result["version"] = ifcopenshell.version
    if result["version"] != "0.8.4":
        raise RuntimeError("expected IfcOpenShell 0.8.4")
    with contextlib.redirect_stdout(sys.stderr):
        model = ifcopenshell.open(str(args.fixture))
        result["schema"] = model.schema_identifier
        result["entity_count"] = len(list(model))
        logger = ifcopenshell.validate.json_logger()
        ifcopenshell.validate.validate(str(args.fixture), logger, express_rules=True)
    result["statements"] = logger.statements
    result["statement_count"] = len(logger.statements)
    result["strict_whole_file"] = "pass" if not logger.statements else "fail"
    code = 0 if not logger.statements else 1
except Exception as error:
    result["error"] = str(error)
    result["traceback"] = traceback.format_exc()
    code = 2
print(json.dumps(result, default=str, ensure_ascii=False))
sys.exit(code)
