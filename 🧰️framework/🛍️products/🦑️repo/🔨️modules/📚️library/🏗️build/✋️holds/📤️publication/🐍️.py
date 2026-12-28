"""🧪️ Oracle of the publication hold: its own reading of the hold file and the same verdict table."""
import json
from pathlib import Path

HERE=Path(__file__).resolve().parent
VECTORS=json.loads((HERE/"🧪️vectors.json").read_text(encoding="utf-8"))
NAMES=json.loads((HERE/"🧬️schema"/"🔣️.json").read_text(encoding="utf-8"))["definitions"]["Policy"]["const"]["names"]
REASONS=("daemon-freeze","grant")

def holds_of(text):
    if text is None: return "file-missing"
    try:
        value=json.loads(text);holds=value["holds"]
        assert value["version"]==1 and all(hold["reason"] in REASONS and isinstance(hold["released"],list) for hold in holds.values())
    except Exception: return "file-invalid"
    return holds

def code(case,name,holds):
    kind=case["machine"]["kind"]
    if kind=="absent" and not case["store"]: return "no-store"
    if isinstance(holds,str): return holds
    if name not in holds: return "not-declared"
    if kind!="origin": return "no-machine" if kind=="absent" else "origin-unknown"
    return "released" if case["machine"]["origin"] in holds[name]["released"] else "held"

def main():
    for case in VECTORS["verdicts"]:
        codes=[code(case,name,holds_of(case["file"])) for name in NAMES]
        assert codes==case["codes"],(case["name"],codes)
        assert any(item not in ("released","no-store") for item in codes)==case["held"],case["name"]
    print(f"publication hold oracle: {len(VECTORS['verdicts'])} verdicts hold")

if __name__=="__main__": main()
