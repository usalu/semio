"""🐍️ Independent oracle for the decision table of one orphan image: reads the facts of every case and prints `[result, reason]` for each."""
import json,sys
def decide(f):
    if not f["withinLimit"]:return ["kept","limit"]
    if f["dryRun"]:return ["kept","dry-run"]
    if f["polite"]=="ok":return ["detached","politely"]
    blocked={"unknown":"holders-unknown","other":"held"}.get(f["holders"])
    if blocked:return ["kept",blocked]
    return ["forced","by-force"] if f["force"]=="ok" else ["kept","failed"]
print(json.dumps([decide(c["facts"]) for c in json.load(sys.stdin)]))
