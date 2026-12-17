import ast
import json
import sqlite3
from pathlib import Path
here = Path(__file__).resolve().parent
rows = json.loads((here / "bim-invoke-cancel-cases.json").read_text())
module = ast.parse((here / "bim-invoke-cancel-probe.py").read_text())
function = next(node for node in module.body if isinstance(node, ast.FunctionDef) and node.name == "is_revision_entry")
namespace = {}
exec(compile(ast.Module(body=[function], type_ignores=[]), "<selector>", "exec"), namespace)
db = sqlite3.connect(":memory:")
for row in rows:
    message = {"method":row["method"], "params":{"progressToken":row["token"],"message":row["message"]}}
    expected = db.execute("select ? = ? and ? = ? and ? = ?", (row["token"], "correct", row["method"], "notifications/progress", row["message"], "reading-document")).fetchone()[0]
    assert bool(expected) == row["matched"] == namespace["is_revision_entry"](message, "correct"), row
print(f"SQLite invoke signal selector: {len(rows)} cases passed")
