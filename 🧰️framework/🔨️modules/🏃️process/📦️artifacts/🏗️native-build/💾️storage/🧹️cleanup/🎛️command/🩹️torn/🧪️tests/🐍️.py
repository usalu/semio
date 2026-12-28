"""🐍️ Independent model of retiring a torn receiver: from its files and the answers of the check, what happens to it and whether earlier writes count."""
import json,sys
def decide(case):
    content=any(path!="image.json" for path in case["files"])
    answers=[row["state"] for row in case["answers"]]
    if answers[0]!="free":outcome="stays"
    elif answers[1]!="free":outcome="returned"
    else:outcome="retained" if content else "deleted"
    return {"outcome":outcome,"quiet":any(path not in ("image.json","fixed.dmg","fixed.dir") for path in case["files"])}
print(json.dumps([decide(case) for case in json.load(sys.stdin)]))
