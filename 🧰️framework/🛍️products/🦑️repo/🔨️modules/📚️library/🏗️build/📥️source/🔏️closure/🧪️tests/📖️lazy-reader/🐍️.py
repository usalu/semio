"""📖️ Independent oracle (standard library only) of the streamed split of a canonical snapshot: reads cases from a JSON file (`snapshot` as the exact text a canonical `JSON.stringify` writes), parses the snapshot as JSON, and prints for each case the structure text (the same text with every `base64` emptied, written the way `JSON.stringify` writes it) and the byte spans of the payloads (start and end offset of each base64 string in the UTF-8 bytes), or null for a text that is not canonical."""
import json, sys

def canonical(text):
    try:
        value = json.loads(text)
    except ValueError:
        return False
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False) == text

def split(text):
    if not canonical(text):
        return None
    value = json.loads(text)
    data = text.encode("utf-8")
    spans, at = [], 0
    for row in value["files"]:
        needle = ('"base64":"' + row["base64"] + '"').encode("utf-8")
        key = data.index(needle, at)
        start = key + len('"base64":"'.encode())
        end = start + len(row["base64"].encode())
        if data[end:end + 12] != b'","imports":':
            return None
        spans.append([start, end])
        at = end
    if not spans:
        return None
    for row in value["files"]:
        row["base64"] = ""
    return {"text": json.dumps(value, separators=(",", ":"), ensure_ascii=False), "spans": spans}

cases = json.load(open(sys.argv[1], encoding="utf-8"))
print(json.dumps([split(case) for case in cases], ensure_ascii=False))
