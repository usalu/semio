"""🔎 Summarize the retained virtual TypeScript diagnostic receipt."""
import collections, json, sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
start = text.index('{\n  "phase"')
value, _ = json.JSONDecoder().raw_decode(text[start:])
errors = value["diagnostics"]
roots = set(value["roots"])
touched = [entry for entry in errors if entry["file"] in roots]
print(json.dumps({"phase": value["phase"], "patchHash": value["patchHash"], "configHash": value["configHash"], "sourceFiles": value["sourceFiles"], "diagnostics": len(errors), "touched": touched, "codes": dict(collections.Counter(entry["code"] for entry in errors)), "files": len(set(entry["file"] for entry in errors))}, ensure_ascii=False))
