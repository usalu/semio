import json,sys

def decide(hedge,case):
    declined=case["fleetAnswer"]=="unavailable"
    answers=case["fleetAnswersAt"]
    executing=case["executingAt"]
    taken=executing is not None and executing<hedge["queuedSeconds"]
    late=executing+hedge["executingSeconds"] if taken else hedge["queuedSeconds"]
    start=answers if declined and answers<=late else late if late<answers else None
    if start is None:
        winner,end="fleet",answers
    else:
        local=start+case["localSeconds"]
        if not declined and (answers<local or case["localKilled"]):
            winner,end="fleet",answers
        else:
            winner,end="local",max(local,answers) if case["localKilled"] else local
    cancel=case["cancelAt"]
    if cancel is not None and cancel<end:
        winner,end,start="cancelled",cancel,start if start is not None and start<cancel else None
    return {"winner":winner,"localStartsAt":start,"endsAt":end}

with open(sys.argv[1],encoding="utf-8") as handle:
    data=json.load(handle)
print(json.dumps({case["id"]:decide(data["hedge"],case) for case in data["cases"]}))
