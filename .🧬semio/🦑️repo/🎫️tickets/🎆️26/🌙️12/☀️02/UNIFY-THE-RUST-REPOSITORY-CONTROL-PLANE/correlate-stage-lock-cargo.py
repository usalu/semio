"""Join completed Stage public runs to their physical Cargo phase ledger."""

import json
from pathlib import Path
import re
import sys

ticket = Path(__file__).parent
root = next(parent for parent in ticket.parents if (parent / "Cargo.toml").is_file())
generated = ticket / "🗑️generated"
routes = generated / "routes"
ledger = root / ".cache/b/r/m/timing/cargo-phases.jsonl"

marks = {}
for file in (ledger.with_suffix(".jsonl.1"), ledger):
    if not file.is_file():
        continue
    with file.open() as stream:
        for line in stream:
            try:
                row = json.loads(line)
            except ValueError:
                continue
            if row.get("command") == "cargo:update":
                marks.setdefault((row["pid"], row.get("request")), []).append(row)

prior = json.loads((routes / "native-stage-lock-e86-public.json").read_bytes())
runs = [(prior["sha256"][:12], row["language"], row["record"], row["wallMs"], row["cargoMs"]) for row in prior["passed"]]
profiles = (routes / "native-stage-lock-6f58-public.log", routes / "native-stage-lock-6f58-de-public.log")
profile = "\n".join(path.read_text() for path in profiles if path.is_file())
segments = re.split(r"(?m)^\[stage\] ", profile)
for runid in dict.fromkeys(re.findall(r"(?m)^Run ([^ :]+): output", profile)):
    directory = root / ".cache/f/runs" / runid
    records = [json.loads(p.read_bytes()) for p in directory.glob("*.json")]
    record = next((row for row in records if row.get("id") == runid), None)
    if record is None or record.get("exitCode") != 0:
        continue
    pid = record["pid"]
    block = next((s for s in segments if f"#repo-profile\tversion=1\tpid={pid}\t" in s), "")
    phases = {parts[2]: float(parts[4]) for line in block.splitlines()
              if len(parts := line.split("\t")) == 7 and parts[0].isdigit()}
    language = "en" if "--lang=en " in record["command"] else "de"
    runs.append(("6f58d57c9364", language, record, phases["cli.dispatch"], phases["stage.lock.cargo"]))

results = []
for subject, language, run, elapsed, registered in runs:
    candidates = []
    for (pid, request), rows in marks.items():
        if not rows or rows[0]["atMs"] < run["startedAtMs"] or rows[-1]["atMs"] > run["finishedAtMs"]:
            continue
        entered = {(row["phase"], row["point"]): row for row in rows}
        required = (("store", "begin"), ("store", "ready"), ("child", "begin"), ("child", "end"), ("consume", "end"))
        if all(key in entered for key in required):
            candidates.append((pid, request, entered))
    if len(candidates) != 1:
        raise ValueError(f"{run['id']} needs one complete matching Cargo phase group, got {len(candidates)}")
    pid, request, phase = candidates[0]
    stamp = lambda first, second: phase[first, second]["atMs"]
    results.append(dict(subject=subject, language=language, run=run["id"], cargoProcess=pid, cargoRequest=request,
                        stageMs=elapsed, registeredCargoMs=registered,
                        beforeCargoLauncherMs=stamp("store", "begin")-run["startedAtMs"],
                        storeMs=stamp("store", "ready")-stamp("store", "begin"),
                        setupAfterStoreMs=stamp("child", "begin")-stamp("store", "ready"),
                        actualCargoMs=stamp("child", "end")-stamp("child", "begin"),
                        afterCargoMs=stamp("consume", "end")-stamp("child", "end")))

out = routes / "stage-lock-cargo-phase-correlation.json"
out.write_text(json.dumps(results, indent=2) + "\n")
print(out)
print(json.dumps(results))
