"""🧪 Independent neutral acceptance-evidence oracle."""
import json
import re
import sys
from pathlib import Path

cases=json.loads(Path(__file__).with_name("acceptance-evidence-cases.json").read_text())
journeys={"sweep-reload-large.ts","sweep-repeat-restore.ts","sweep-wide-edit.ts","sweep-wave3.ts","static-reconnect.ts","sweep-batch2.ts","probe-large-cancel.ts","pdf-pane-journey.ts","sweep-removal.ts","acro-widget-journey.ts","sweep-persistence.ts"}
def passes(job,value):
    script=job["script"]
    if script == "sweep-reload-large.ts":
        specs = {"1200k": (1100000, 1300000, 6, "080369f4d7f3d6bacac1fba6efe18b71b6639e362b4838e4d64ca1056b9cea96"),
                 "3m": (2800000, 3100000, 15, "ab10d506bb7cf778b73bfeb4511e1e1293fb72c774e2dcb396f9173dd0939533"),
                 "8m": (7800000, 8300000, 41, "1bae17b9c8213ecd9c748d13d5ec1b44f7e51e8f191406e9b9fce0780dbcb5ec")}
        args = job.get("args", [])
        if len(args) != 1 or args[0] not in specs or job.get("name") != "large-" + args[0] or not isinstance(value, list) or len(value) != 1 or not isinstance(value[0], dict):
            return False
        size = args[0]
        low, high, images, sample = specs[size]
        row = value[0]
        detail = row.get("evidence")
        if not isinstance(detail, dict) or not isinstance(detail.get("saved"), dict):
            return False
        saved_result = detail["saved"]
        proof = saved_result.get("witness")
        if not isinstance(proof, dict) or not isinstance(proof.get("source"), dict) or not isinstance(proof.get("saved"), dict) or not isinstance(detail.get("storedBytesAfterReload"), dict):
            return False
        source, saved = proof["source"], proof["saved"]
        positive = lambda number: type(number) is int and 0 < number <= 9007199254740991
        digest = lambda value: isinstance(value, str) and re.fullmatch(r"[a-f0-9]{64}", value) is not None
        return (row.get("step") == "reload " + size + ": opens after a reload with the edit, takes another and saves" and row.get("pass") is True
                and detail.get("size") == size and detail.get("phase") == "complete" and all(detail.get(key) is True for key in ("edit", "opensWithEdit", "furtherEdit"))
                and positive(detail.get("largestStored")) and any(positive(number) for number in detail["storedBytesAfterReload"].values())
                and detail.get("refused") == [] and detail.get("faults") == [] and saved_result.get("ok") is True
                and proof.get("schema") == "semio.pdf.reload-large.evidence/v1" and proof.get("fixture") == size
                and proof.get("markers") == ["Edit one", "Edit two"] and proof.get("readers") == ["pymupdf", "pypdf"]
                and type(source.get("pages")) is int and source["pages"] == 1 and type(source.get("images")) is int and source["images"] == images
                and source.get("sampleSha256") == sample and positive(source.get("bytes")) and low <= source["bytes"] <= high
                and type(detail.get("fileBytes")) is int and source["bytes"] == detail["fileBytes"] and digest(source.get("sha256"))
                and type(saved.get("pages")) is int and saved["pages"] == 1 and positive(saved.get("bytes")) and digest(saved.get("sha256"))
                and saved["sha256"] != source["sha256"])
    if script in journeys:
        if not isinstance(value,list) or not value or not all(isinstance(row,dict) and isinstance(row.get("step"),str) and bool(row["step"].strip()) and row.get("pass") is True for row in value):
            return False
        if script == "sweep-repeat-restore.ts":
            args = job.get("args", [])
            if len(args) != 1 or args[0] not in {"900k", "1200k", "3m", "8m"} or job.get("name") != "repeat-" + args[0]:
                return False
            fixture, = args
            cycle = "repeat " + fixture + ": two edits survive two reloads and both Saves preserve images"
            reports = [row.get("evidence") for row in value if row["step"] == cycle]
            fields = ("expectedFilename", "firstSuggestedFilename", "secondSuggestedFilename")
            return len(reports) == 1 and isinstance(reports[0], dict) and [reports[0].get(field) for field in fields] == [f"reload-{fixture}.pdf"] * 3
        return True
    if script == "sweep-merge-pages-draft.ts":
        args = job.get("args", [])
        if len(args) != 1 or args[0] not in ("en", "de") or job.get("name") != "merge-pages-" + args[0] or not isinstance(value, list) or len(value) != 2:
            return False
        locale = args[0]
        row, console = value
        if not isinstance(row, dict) or not isinstance(console, dict):
            return False
        detail, console_detail = row.get("evidence"), console.get("evidence")
        if not isinstance(detail, dict) or not isinstance(console_detail, dict):
            return False
        details = detail.get("details")
        text = lambda stage: "both independent PDF readers agree on " + stage + " page order, text and media boxes"
        history = job.get("env", {}).get("PDF_MERGE_HISTORY") == "1"
        stages = ["merged", "target", "merged", "merged"] if history else ["merged", "merged"]
        return (row.get("step") == locale + ": public PDF page merge survives Save and reopen" and row.get("pass") is True
                and all(detail.get(key) is True for key in ("source", "target", "opened", "picker", "merged", "reopened"))
                and [detail.get(key) for key in ("beforeCurrent", "beforeTotal", "mergedTotal", "reopenedTotal")] == [2, 3, 5, 5]
                and all(type(detail.get(key)) is int for key in ("beforeCurrent", "beforeTotal", "mergedTotal", "reopenedTotal"))
                and detail.get("phase") == "complete" and detail.get("error") == ""
                and isinstance(details, list) and len(details) == len(stages) + 1 and all(isinstance(item, str) for item in details)
                and details[0].strip().splitlines() == [text("target"), text("source")] and all(item.strip() == text(stage) for item, stage in zip(details[1:], stages))
                and (not history or all(detail.get(key) is True for key in ("historyRequested", "undone", "redone")))
                and console.get("step") == locale + " page merge: no console errors beyond known noise" and console.get("pass") is True
                and console_detail.get("faults") == [])
    if script=="pages-browser-engines.ts":
        if not isinstance(value,list) or len(value)!=1 or not isinstance(value[0],dict): return False
        row=value[0]; d=row.get("details",{}); ready=d.get("readiness",{}); locale=job["env"]["PDF_BROWSER_LOCALES"]
        return row.get("engine")==job["args"][0] and row.get("pass") is True and d.get("locale")==locale and ready.get("semioOsReady")=="stdio-pdf-1-7" and isinstance(ready.get("lang"),str) and ready["lang"].startswith(locale[:2]) and d.get("painted") is True and d.get("faults")==[] and d.get("violations")==[] and d.get("interactionError")=="" and d.get("previewDecorative") is True
    if script=="pages-firefox-native.mjs":
        return isinstance(value,dict) and value.get("ready")=="stdio-pdf-1-7" and value.get("painted") is True and value.get("typedTitle")=="Firefox edit" and value.get("restoredTitle")==value["typedTitle"] and type(value.get("checkpointCount")) is int and value["checkpointCount"]>=1
    return False
selected = [row for row in cases if row["job"]["script"] == sys.argv[1]] if len(sys.argv) == 2 else cases
if not selected or len(sys.argv) > 2:
    raise SystemExit("expected an optional known script name")
for row in selected:
    assert passes(row["job"],row["value"]) is row["pass"],row["name"]
print(f"{len(selected)} independent evidence cases passed")
