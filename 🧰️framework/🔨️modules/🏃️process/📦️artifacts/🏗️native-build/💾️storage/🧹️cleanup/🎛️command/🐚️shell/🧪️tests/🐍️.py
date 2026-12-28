"""🐍️ Independent model of the two movers of a never published or unmounted receiver: from the tree and the answers of the check, what happens and whether earlier writes count."""
import json,sys
def decide(case):
    content=any(body is not None for body in case["tree"].values())
    answers=[row["state"] for row in case["answers"]]
    if answers[0]!="free":outcome="stays"
    elif answers[1]!="free":outcome="returned"
    else:outcome="removed" if case["mover"]=="shell" and not content else "moved"
    return {"outcome":outcome,"quiet":content}
print(json.dumps([decide(case) for case in json.load(sys.stdin)]))
