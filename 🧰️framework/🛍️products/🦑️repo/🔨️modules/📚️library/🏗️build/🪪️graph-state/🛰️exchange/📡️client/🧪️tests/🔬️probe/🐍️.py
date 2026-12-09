"""🔬 Independent oracle of the probe breaker: a closed breaker lets every request through; the first failure opens it; while open, one request at a time (the probe) is sent and every other lookup is a local miss; an answered request closes the breaker only when it was sent after the breaker opened."""
import json, sys

def run(case):
    opened_at = None
    probe = None
    seq = 0
    sent = {}
    out = []
    def finish(index, answer):
        nonlocal opened_at, probe, seq
        seq += 1
        info = sent[index]
        if probe == index:
            probe = None
        if answer == "fail":
            opened_at = seq
        elif opened_at is not None and info["seq"] > opened_at:
            opened_at = None
    for index, step in enumerate(case["steps"]):
        if step["op"] == "settle":
            finish(step["of"], step["answer"])
            out.append("settled")
            continue
        if opened_at is not None and probe is not None:
            out.append("local")
            continue
        seq += 1
        sent[index] = {"seq": seq}
        if opened_at is not None:
            probe = index
        if step["answer"] == "hold":
            out.append("remote")
            continue
        finish(index, step["answer"])
        out.append("remote")
    return {"calls": out, "open": opened_at is not None, "remote": out.count("remote")}

data = json.load(open(sys.argv[1]))
print(json.dumps([dict(name=c["name"], **run(c)) for c in data["cases"]]))
