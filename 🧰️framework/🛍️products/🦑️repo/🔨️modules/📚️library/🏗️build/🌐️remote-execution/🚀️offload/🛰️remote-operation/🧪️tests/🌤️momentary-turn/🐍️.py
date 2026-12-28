"""Independent oracle of the momentary turns of `repo fleet run --on any`: an answer passes by itself when it is an infrastructure failure, a refusal without a stated reason or one whose cause the schema lists as waiting; one that does not pass keeps the run from waiting. Prints per scenario of 🔣️.json whether any worker is asked once more."""
import json, sys

fixture = json.load(open(sys.argv[1], encoding="utf-8"))
waiting = json.load(open(sys.argv[2], encoding="utf-8"))["policy"]["waiting"]

def passes(answer):
    if answer in ("infrastructure", "unstated"):
        return True
    return fixture["causes"].get(answer, answer.removeprefix("refused-")) in waiting["refused"]

print(json.dumps([all(passes(answer) for answer in row["answers"]) for row in fixture["scenarios"]]))
