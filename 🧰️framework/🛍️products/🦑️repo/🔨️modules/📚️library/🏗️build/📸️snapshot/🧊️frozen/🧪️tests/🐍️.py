import json,sys

def decision(frozen,after,live):
    if after==frozen:
        return "keep"
    if after is None:
        return "removed"
    if live==frozen:
        return "adopt"
    return "same" if live==after else "conflict"

def verdict(frozen,live,adopted):
    changed=sorted((p for p in frozen if live.get(p)!=frozen[p] and not (p in adopted and adopted[p]==live.get(p))),key=lambda p:p.encode("utf-8"))
    return {"kind":"void" if changed else "valid","changed":changed}

fixture=json.load(open(sys.argv[1],encoding="utf-8"))
print(json.dumps({"decisions":[decision(c["frozen"],c["after"],c["live"]) for c in fixture["decisions"]],"verdicts":[verdict(c["frozen"],c["live"],c["adopted"]) for c in fixture["verdicts"]]},ensure_ascii=False))
