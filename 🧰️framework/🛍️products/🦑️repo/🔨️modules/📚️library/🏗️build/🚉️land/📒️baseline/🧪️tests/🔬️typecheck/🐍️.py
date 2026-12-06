#!/usr/bin/env python3
"""🐍️ Independent model of the typecheck baseline rules (standard library only): reads `{"cases":[...],"normalize":[...]}` on stdin and prints the verdict of every error row, the anchor of every anchor case, the normalized message of every normalize case and the verdicts of every program case (the diagnostics of the compiler are given, the anchors are derived here from the sources)."""
import json
import re
import sys


def escaped(text):
    units = text.encode("utf-16-le")
    out = []
    for i in range(0, len(units), 2):
        unit = units[i] | (units[i + 1] << 8)
        out.append(chr(unit) if unit < 128 else "\\u%04X" % unit)
    return "".join(out)


def normalize(message, roots):
    for root in roots:
        message = message.replace(root, "").replace(escaped(root), "")
    message = re.sub(r"(\.(?:d\.ts|[cm]?[jt]sx?)):\d+(?::\d+)?", r"\1", message)
    return " ".join(message.split())


def anchor(source, line):
    if source is None or line < 1:
        return None
    lines = re.split(r"\r\n|\r|\n", source)
    if line > len(lines):
        return None
    text = " ".join(lines[line - 1].split())
    return text[:400] if text else None


def key(file, code, anch, message, roots):
    tail = "~" + normalize(message, roots) if anch is None else "@" + anch
    return file + "\n" + code + "\n" + tail


def judge(live, rows):
    left = {}
    for file, known in live.items():
        if known is None:
            continue
        counts = {}
        for row in known:
            k = key(file, row["code"], row.get("anchor"), row["message"], [])
            counts[k] = counts.get(k, 0) + 1
        left[file] = counts
    out = []
    for row in rows:
        file = row["file"]
        if file not in left:
            out.append("unknown")
            continue
        k = key(file, row["code"], row.get("anchor"), row["message"], [])
        if left[file].get(k, 0) == 0:
            out.append("new")
        else:
            left[file][k] -= 1
            out.append("live-red")
    return out


def program(case):
    def anchored(files, diags):
        return [dict(d, anchor=anchor(files.get(d["file"]), d["line"])) for d in diags]
    live = {}
    for d in anchored(case["live"], case["liveDiagnostics"]):
        live.setdefault(d["file"], []).append(d)
    for file in case["live"]:
        live.setdefault(file, [])
    return judge(live, anchored(case["stage"], case["stageDiagnostics"]))


def classify(case):
    return judge(case["live"], case["rows"])


def measure(case):
    out, unkeyed = [], 0
    for row in case["files"]:
        if row["cached"]:
            continue
        if not row["keyed"]:
            if not row["exists"] or unkeyed >= case["limit"]:
                continue
            unkeyed += 1
        out.append(row["file"])
    return out


ERROR = re.compile(r"^(.+?)\((\d+),(\d+)\): (?:error|Fehler) (TS\d+): (.*)$")
DRIFTS = [
    ("undeclared", re.compile(r"^(.+?): (?:export|Export) (\S+) (?:is not declared|ist nicht deklariert)$")),
    ("phantom", re.compile(r"^(.+?): (\S+) (?:is declared but|ist deklariert, aber) (.+?) (?:does not export it|exportiert es nicht)$")),
    ("arity", re.compile(r"^(.+?): (\S+) (?:takes|hat dort) (.*?) (?:parameters there but|Parameter, aber) (.*?) in (.+?)$")),
]
TOTALS = re.compile(r"^typecheck: (?:FAILED, (\d+) errors, (\d+) declaration drifts|FEHLGESCHLAGEN, (\d+) Fehler, (\d+) Deklarationsabweichungen|(?:passed|bestanden)), ")


def read(lines):
    items, totals = [], None
    for raw in lines:
        line = raw.strip()
        m = TOTALS.match(line)
        if m:
            nums = [g for g in m.groups() if g is not None]
            totals = (int(nums[0]), int(nums[1])) if nums else (0, 0)
            continue
        m = ERROR.match(line)
        if m:
            items.append(("error", m.group(1), m.group(4), m.group(5)))
            continue
        for kind, pattern in DRIFTS:
            m = pattern.match(line)
            if m:
                g = m.groups()
                parts = [g[1]] if kind == "undeclared" else [g[1], g[2]] if kind == "phantom" else [g[1], g[4], g[2], g[3]]
                items.append(("drift", g[0], "drift." + kind, " ".join(p for p in parts if p)))
                break
    if totals is None:
        return None
    errors = [i for i in items if i[0] == "error"]
    drifts = [i for i in items if i[0] == "drift"]
    if len(errors) != totals[0] or len(drifts) != totals[1] or sum(totals) == 0:
        return None
    return errors + drifts


def split(case):
    stage, live = read(case["lines"]), read(case["live"])
    if stage is None:
        return {"unreadable": True, "verdicts": [], "passed": False}
    roots = [case["overlay"], case["root"]]
    left = {}
    for _, file, code, message in live or []:
        k = (file, code, normalize(message, roots))
        left[k] = left.get(k, 0) + 1
    verdicts = []
    for _, file, code, message in stage:
        k = (file, code, normalize(message, roots))
        if left.get(k, 0) > 0:
            left[k] -= 1
            verdicts.append("live-red")
        else:
            verdicts.append("new")
    return {"unreadable": False, "verdicts": verdicts, "passed": "new" not in verdicts}


document = json.load(sys.stdin)
print(json.dumps({
    "cases": [classify(c) for c in document["cases"]],
    "measure": [measure(c) for c in document["measure"]],
    "anchor": [anchor(c["source"], c["line"]) for c in document["anchor"]],
    "programs": [program(c) for c in document["programs"]],
    "normalize": [normalize(c["message"], c["roots"]) for c in document["normalize"]],
    "splits": [split(c) for c in document["splits"]],
}, ensure_ascii=False))
