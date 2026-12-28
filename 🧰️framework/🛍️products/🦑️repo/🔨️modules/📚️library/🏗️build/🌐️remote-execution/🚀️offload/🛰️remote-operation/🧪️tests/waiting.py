"""Independent oracle of the waiting rule of `repo fleet run --on any`: from the typed refusal reasons of waiting.json (a refusal that states none passes by itself) and the lists of the schema it prints, per scenario, whether the operation goes into the scheduler queue after the workers were asked, and per language the lines that name the workers that are no candidates."""
import json, sys
from pathlib import Path

def queued(declines, waiting):
    seen = []
    for row in declines:
        if row == "queue" or "refusal" not in row:
            seen.append(("momentary", "excluded"))
            continue
        refusal = row["refusal"]
        stage, predicate = refusal["stage"], refusal["predicate"]
        listed = predicate == "open" or predicate in waiting[stage]
        assert refusal["momentary"] == listed or predicate == "not-ready" and refusal["momentary"], refusal
        seen.append(("momentary" if refusal["momentary"] else "gone" if predicate == "absent" else "permanent", stage))
    if any(kind == "permanent" and stage == "refused" for kind, stage in seen):
        return False
    return any(kind in ("momentary", "gone") for kind, _ in seen)

fixture = json.load(open(sys.argv[1]))
schema = json.load(open(sys.argv[2]))

def said(language, why):
    words = schema["messages"][language]
    refusal = fixture["reasons"]["decline"]["refusal"]
    last = words["why.queue-reasons"].replace("{reasons}", f'{refusal["worker"]} {refusal["predicate"]}')
    ran_out = words["why.queue"].replace("{seconds}", str(fixture["budgetSeconds"])) + last + (words["why.queue-others"].replace("{why}", why) if why else "")
    return words["line.waiting-others"].replace("{operation}", "leases status").replace("{why}", why), words["fault.unavailable"].replace("{detail}", ran_out)

reasons = {}
for language in ("en", "de"):
    others, fault = said(language, fixture["reasons"]["refused"][language])
    reasons[language] = {"others": others, "fault": fault, "bare": said(language, "")[1]}
present = [[origin for origin in row["candidates"] if row["states"].get(origin) != "absent"] for row in fixture["load"]]
stages = json.load(open(Path(sys.argv[1]).with_name("waiting-stages.json")))
print(json.dumps({"accepted": ["EXECUTING" in row["stages"] for row in stages["cases"]], "present": present, "queued": [queued(row["declines"], schema["policy"]["waiting"]) for row in fixture["scenarios"]], "reasons": reasons}))
