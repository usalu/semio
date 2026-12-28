"""Independent oracle of the writer rule: packed objects only when the generation the current record names declares that it reads them."""
import json, re, sys
def parsed(text):
    try: return json.loads(text) if text is not None else None
    except ValueError: return None
def packs(case):
    current = parsed(case["current"])
    generation = current.get("generation") if isinstance(current, dict) else None
    if not isinstance(generation, str) or not re.fullmatch(r"[0-9a-f]{64}", generation): return False
    declared = parsed(case["declarations"].get(generation))
    return isinstance(declared, dict) and declared.get("version") == 1 and "packed" in declared.get("formats", [])
data = json.load(sys.stdin)
print(json.dumps([packs(c) for c in data["cases"]]))
