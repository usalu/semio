"""Independent oracle of the waiting rule of `repo fleet run --on any`: from the closed scheduler refusals of waiting.json and the lists of the schema it prints, per scenario, whether the operation goes into the scheduler queue after the workers were asked."""
import json, re, sys

REFUSAL = re.compile(r'^No compatible worker can accept this action \(\d+ workers, \d+ compatible \(pinned to ([A-Za-z0-9._-]{1,64})\), \d+ with headroom, \d+ eligible(?:; \1 (excluded|refused) by ([a-z-]+)(?:: \d+ of \d+ MB)?(?: saying "[^"\x00-\x1f\x7f-\x9f]{1,800}")?)?\)$')

def queued(declines, waiting):
    seen = []
    for text in declines:
        if text == "queue":
            seen.append(("momentary", "excluded"))
            continue
        found = REFUSAL.match(text)
        if not found:
            return False
        stage, predicate = found.group(2), found.group(3)
        if stage is None:
            seen.append(("momentary", "open"))
        else:
            seen.append(("momentary" if predicate in waiting[stage] else "permanent", stage))
    if any(kind == "permanent" and stage == "refused" for kind, stage in seen):
        return False
    return any(kind == "momentary" for kind, _ in seen)

fixture = json.load(open(sys.argv[1]))
schema = json.load(open(sys.argv[2]))
print(json.dumps([queued(row["declines"], schema["policy"]["waiting"]) for row in fixture["scenarios"]]))
