"""🧭 Generate only the DIN 4108 trace twin from its authored JSON."""

import importlib.util
import json
from pathlib import Path

ticket = Path(__file__).resolve().parent
root = next(parent.parent for parent in ticket.parents if parent.name == ".🧬semio")
generator = root / "✏️s/🔌️plugins/📕️norm/⚖️compliance/🧭️spec-trace/🧰️codegen/🐍️.py"
spec = importlib.util.spec_from_file_location("trace_codegen", generator)
module = importlib.util.module_from_spec(spec)
spec.loader.exec_module(module)
path = Path(module.trace_dir("iso16757")) / "🔣️.json"
module.write("iso16757", json.loads(path.read_text(encoding="utf-8")))
