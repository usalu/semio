"""📸️ Independent model of the index snapshot: one header line {"version":1,"savedAt":ms}, one line per entry [key,size,accessed] or [key,size,accessed,meta], one end line {"end":n}. A pass reads every file again only without rows or once the full scan interval passed. Reads {"op":"scans","rows","fullScanMilliseconds"}, {"op":"encode","savedAt","rows"} or {"op":"decode","text"} from stdin and writes {"text"} or {"ok","savedAt","entries"} / {"ok":false,"reason"} (truncated: the end line is missing or counts another number, version: another version, damaged: a line that does not parse or is no entry).
Der unabhängige Rechner des Index-Schnappschusses."""
import json
import sys


def dump(value):
    return json.dumps(value, separators=(",", ":"), ensure_ascii=False)


def encode(savedAt, rows):
    return "\n".join([dump({"version": 1, "savedAt": savedAt})] + [dump(row) for row in rows] + [dump({"end": len(rows)})]) + "\n"


def decode(text):
    saved = None
    entries = 0
    ended = None
    for line in text.split("\n"):
        if line == "":
            continue
        if ended is not None:
            return {"ok": False, "reason": "damaged"}
        try:
            value = json.loads(line)
        except ValueError:
            return {"ok": False, "reason": "damaged"}
        if saved is None:
            if not isinstance(value, dict) or value.get("version") != 1:
                return {"ok": False, "reason": "version"}
            if not isinstance(value.get("savedAt"), (int, float)):
                return {"ok": False, "reason": "damaged"}
            saved = value["savedAt"]
        elif isinstance(value, list):
            if len(value) not in (3, 4) or not isinstance(value[0], str) or not isinstance(value[1], (int, float)) or not isinstance(value[2], (int, float)) or value[1] < 0 or (len(value) == 4 and not isinstance(value[3], dict)):
                return {"ok": False, "reason": "damaged"}
            entries += 1
        elif isinstance(value, dict) and isinstance(value.get("end"), (int, float)):
            ended = value["end"]
        else:
            return {"ok": False, "reason": "damaged"}
    if saved is None or ended != entries:
        return {"ok": False, "reason": "truncated"}
    return {"ok": True, "savedAt": saved, "entries": entries}


def full(row, interval):
    return not row["indexed"] or row["sinceFullMilliseconds"] >= interval


request = json.load(sys.stdin)
if request["op"] == "scans":
    print(json.dumps([full(row, request["fullScanMilliseconds"]) for row in request["rows"]]))
elif request["op"] == "encode":
    print(json.dumps({"text": encode(request["savedAt"], request["rows"])}))
else:
    print(json.dumps(decode(request["text"])))
