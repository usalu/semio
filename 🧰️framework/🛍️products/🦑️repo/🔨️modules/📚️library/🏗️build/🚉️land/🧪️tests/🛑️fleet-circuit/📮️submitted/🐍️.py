"""🐍️ Independent model of the fleet circuit: reads the vectors on stdin and prints for every row whether the circuit is open after each answer, found by looking back over the whole history instead of counting."""
import json,sys
document=json.load(sys.stdin);limits=document["limits"]
def infrastructure(answer): return answer["kind"]=="unavailable" and answer.get("reason")=="infrastructure"
def opened(history):
    told=[answer for answer in history if not (answer["kind"]=="unavailable" and answer.get("reason") in ("cancelled","circuit-open","disabled"))]
    last=max((index for index,answer in enumerate(told) if not infrastructure(answer)),default=-1)
    tail=told[last+1:]
    early=[answer for answer in tail if answer.get("submitted") is False]
    return len(tail)-len(early)>=limits["infrastructureRefusals"] or len(early)>=limits["unsubmittedRefusals"]
print(json.dumps([[any(opened(row["answers"][:stop]) for stop in range(1,end+1)) for end in range(1,len(row["answers"])+1)] for row in document["rows"]]))
