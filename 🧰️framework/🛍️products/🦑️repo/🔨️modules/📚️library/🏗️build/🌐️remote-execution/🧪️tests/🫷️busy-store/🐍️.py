"""🫷️ Independent model of a client whose concurrent requests meet a store that sheds load: the first wave goes out together, afterwards one request asks again per pause (the named time, doubled per refusal, capped) until the store answers, when the rest follow, or until it refused for the whole bound.
Das unabhängige Modell eines Clients vor einem ausgelasteten Speicher."""
import json
import sys


def outcome(vectors, jam):
    count, hint, cap, bound = vectors["requests"], vectors["retryAfterSeconds"] * 1000, vectors["capMilliseconds"], vectors["busyMilliseconds"]
    if jam <= 0:
        return {"sent": count, "answered": count, "milliseconds": 0}
    sent, now, streak = count, 0, 0
    while True:
        now += min(cap, hint * 2 ** streak)
        streak += 1
        sent += 1
        if now >= jam:
            return {"sent": sent + count - 1, "answered": count, "milliseconds": now}
        if now >= bound:
            return {"sent": sent, "answered": 0, "milliseconds": now}


if __name__ == "__main__":
    vectors = json.load(sys.stdin)
    json.dump([outcome(vectors, scenario["jamMilliseconds"]) for scenario in vectors["scenarios"]], sys.stdout)
