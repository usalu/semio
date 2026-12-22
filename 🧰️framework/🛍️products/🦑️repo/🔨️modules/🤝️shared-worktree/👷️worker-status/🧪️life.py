"""💓️ Independent oracle of the life probe of the worker status install: decides every look of `🧪️life.json` in SQLite against lifeMilliseconds of `🧬️service.json#/$defs/lifecycle` (`#/$defs/life`), parses every definition with plistlib to name the consent binary and folder (below the `HOME` the definition sets, else the given home) (`#/$defs/consentSubject`), validates the vectors with the third-party jsonschema where installed, and prints `{"verdicts": {name: verdict}, "subjects": {name: subject}, "linuxUnits": {name: unit or null}, "linuxLooks"|"windowsLooks": {name: {look, verdict}}}` as JSON; the life unit of Linux is derived line by line (the test compares it with the implementation) and the looks of systemd and the Windows task are parsed as `key=value` lines; exits 1 when one differs from the stored expectation. Shares no code with `🍎️macos/🟦️.ts`.
@see ./🧪️life.json
@see ./🧪️life.schema.json"""
import json
import plistlib
import sqlite3
import sys
from pathlib import PurePosixPath, Path

HERE = Path(__file__).parent
CASES = json.loads((HERE / "🧪️life.json").read_text(encoding="utf8"))
SERVICE = json.loads((HERE / "🧬️service.json").read_text(encoding="utf8"))["$defs"]
BOUND = SERVICE["lifecycle"]["const"]["lifeMilliseconds"]

try:
    import jsonschema
    jsonschema.validate(CASES, json.loads((HERE / "🧪️life.schema.json").read_text(encoding="utf8")))
    jsonschema.validate([row["expected"] for row in CASES["verdicts"]], {"type": "array", "items": SERVICE["life"]})
    for row in CASES["verdicts"]:
        jsonschema.validate(row["look"], SERVICE["lifeLook"])
    for row in CASES["subjects"]:
        jsonschema.validate(row["expected"], SERVICE["consentSubject"])
except ImportError:
    print("jsonschema is not installed: schema validation skipped", file=sys.stderr)

db = sqlite3.connect(":memory:")
db.execute("create table looks(name text, marked integer, loaded integer, running integer, exited integer, elapsed integer)")
db.executemany("insert into looks values (?,?,?,?,?,?)", [(row["name"], *(row["look"][key] for key in ("marked", "loaded", "running", "exited", "elapsedMilliseconds"))) for row in CASES["verdicts"]])
VERDICT = """select name, case
  when marked then 'alive'
  when not loaded or (not running and exited) then 'failed'
  when elapsed < :bound then 'wait'
  when running then 'held'
  else 'silent' end from looks"""
verdicts = dict(db.execute(VERDICT, {"bound": BOUND}).fetchall())


def fields(text):
    return dict(line.strip().split("=", 1) for line in text.splitlines() if "=" in line)


def linux_look(row):
    found = fields(row["show"])
    loaded = found.get("LoadState") == "loaded"
    stamp = found.get("ExecMainExitTimestampMonotonic", "")
    return {"marked": row["marked"], "loaded": loaded, "running": loaded and found.get("ActiveState") in ("active", "activating", "reloading"), "exited": loaded and stamp.isdigit() and int(stamp) > 0}


def windows_look(row):
    found = fields(row["look_text"])
    state, last = found.get("State", ""), found.get("LastTaskResult", "")
    loaded = state not in ("", "Absent")
    ran = last.lstrip("-").isdigit() and last not in ("267011", "267009")
    return {"marked": row["marked"], "loaded": loaded, "running": loaded and state == "Running", "exited": loaded and state != "Running" and ran}


def judged(rows, look):
    table = sqlite3.connect(":memory:")
    table.execute("create table looks(name text, marked integer, loaded integer, running integer, exited integer, elapsed integer)")
    found = {row["name"]: look(row) for row in rows}
    table.executemany("insert into looks values (?,?,?,?,?,?)", [(row["name"], *(found[row["name"]][key] for key in ("marked", "loaded", "running", "exited")), row["elapsedMilliseconds"]) for row in rows])
    return {name: {"look": found[name], "verdict": verdict} for name, verdict in table.execute(VERDICT, {"bound": BOUND}).fetchall()}


def systemd_quote(value):
    return '"' + value.replace("\\", "\\\\").replace('"', '\\"').replace("%", "%%").replace("$", "$$") + '"'


def life_unit(unit, marker):
    lines, out, done = unit.split("\n"), [], {"exec": False, "restart": False, "restartsec": False, "description": False}
    for line in lines:
        if line == "[Install]":
            return "\n".join(out) + "\n" if done["exec"] else None
        if not done["exec"] and line.startswith("ExecStart="):
            head, separator, rest = line.partition(" ./📜️script.ts ")
            words = rest.split()
            if separator and words and words[0] == "serve":
                out.append(f"{head} ./📜️script.ts life {systemd_quote(marker)}")
                done["exec"] = True
                continue
        if not done["restart"] and line.startswith("Restart="):
            out.append("Restart=no"); done["restart"] = True; continue
        if not done["restartsec"] and line.startswith("RestartSec="):
            done["restartsec"] = True; continue
        if not done["description"] and line.startswith("Description="):
            out.append(line + " (life probe)"); done["description"] = True; continue
        out.append(line)
    return "\n".join(out) if done["exec"] else None


def subject(plist, home):
    value = plistlib.loads(plist.encode())
    directory = value.get("WorkingDirectory", "")
    base = PurePosixPath(value.get("EnvironmentVariables", {}).get("HOME", home))
    folder = next((str(base / name) for name in ("Documents", "Desktop", "Downloads") if PurePosixPath(directory) == base / name or (base / name) in PurePosixPath(directory).parents), directory)
    programs = value.get("ProgramArguments", [])
    return {"binary": programs[0] if programs else "", "folder": folder, "directory": directory}


subjects = {row["name"]: subject(row["plist"], row["home"]) for row in CASES["subjects"]}
units = {row["name"]: life_unit(row["unit"], row["marker"]) for row in CASES["linuxUnits"]}
linux, windows = judged(CASES["linuxLooks"], linux_look), judged(CASES["windowsLooks"], windows_look)
print(json.dumps({"verdicts": verdicts, "subjects": subjects, "linuxUnits": units, "linuxLooks": linux, "windowsLooks": windows}, ensure_ascii=False))
same = all(verdicts[row["name"]] == row["expected"] for row in CASES["verdicts"]) and all(subjects[row["name"]] == row["expected"] for row in CASES["subjects"])
same = same and all(found[row["name"]] == {"look": row["look"], "verdict": row["verdict"]} for found, key in ((linux, "linuxLooks"), (windows, "windowsLooks")) for row in CASES[key])
same = same and units["no script to probe"] is None and units["a different verb"] is None and all(units[name] is not None for name in units if name not in ("no script to probe", "a different verb"))
sys.exit(0 if same else 1)
