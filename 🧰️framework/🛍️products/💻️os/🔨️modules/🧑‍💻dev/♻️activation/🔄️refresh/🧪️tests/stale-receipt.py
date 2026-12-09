"""🐍️ Independent oracle of the activation artifact digest: framing of every file by hashlib, support digest first, then the component digest."""
import hashlib, json, pathlib, sys

fixture = json.loads((pathlib.Path(__file__).parent / "stale-receipt.json").read_text(encoding="utf-8"))
font_name = sys.argv[1]
bridge_name = sys.argv[2]

def digest(files):
    result = hashlib.sha256()
    for name, content in sorted(files.items(), key=lambda row: row[0].encode("utf-16-be")):
        data = content.encode()
        result.update((json.dumps([name, len(data)], ensure_ascii=False, separators=(",", ":")) + "\n").encode())
        result.update(data)
    return result.hexdigest()

support = digest({**fixture["supportFiles"], font_name: fixture["font"]})
component = fixture["component"]
print(json.dumps({key: hashlib.sha256((support + digest({bridge_name: component[key]})).encode()).hexdigest() for key in ("bridge", "rebuiltBridge")}))
