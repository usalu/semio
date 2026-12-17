import json
from pathlib import Path
rows = json.loads(Path(__file__).with_name("🔣️.json").read_text())["cases"]
print(json.dumps(["code" if r["ready"] and r["alive"] and r["same"] else "limit" for r in rows]))
