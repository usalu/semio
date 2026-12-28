"""✂️ Independent model of the waiting for a fresh replica cut: a requester asks every heartbeat until the cut is fresh, the run is cancelled or the one budget of the job is spent; the wait in the queue that follows gets what is left, and says every ten seconds how long no position was written. Prints per case of no-cut.json the asks, the ending, what was said and the queue wait."""
import json, sys

HEARTBEAT, SAY = 2000, 10000


def run(row):
    until, now, asks, said, last = row["budgetSeconds"] * 1000, 0, 1, [], None
    fresh = lambda: row["freshAfterMilliseconds"] is not None and now >= row["freshAfterMilliseconds"]
    cancelled = lambda: row["cancelAfterMilliseconds"] is not None and now >= row["cancelAfterMilliseconds"]
    while not fresh() and not cancelled() and now < until:
        if last is None or now - last >= SAY:
            last = now
            age = now // 1000 if row["writtenSecondsAgo"] is None else row["writtenSecondsAgo"] + now // 1000
            said.append([age, -((now - until) // 1000)])
        now += HEARTBEAT
        asks += 1
    code = "cancelled" if cancelled() else "unavailable" if fresh() else "no-cut"
    return {"asks": asks, "code": code, "said": said, "queueMilliseconds": [max(1, until - now)] if code == "unavailable" else []}


print(json.dumps([run(row) for row in json.load(open(sys.argv[1], encoding="utf-8"))["cases"]]))
