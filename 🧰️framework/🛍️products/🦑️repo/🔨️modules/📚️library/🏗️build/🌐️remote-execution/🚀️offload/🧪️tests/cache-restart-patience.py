"""🩺️ Independent model of the health probe's patience with a restarting cache: the first request is made at once; after a refused connection the probe asks again every retry interval while the next request would still start before the deadline (and only when it may retry an unreachable cache); it reports healthy at the first answer and a connection failure otherwise.
Das unabhängige Modell der Geduld der Gesundheitsprobe mit einem neu startenden Cache."""
import json
import sys


def verdict(request, case):
    retry, deadline = request["retryMilliseconds"], case["deadlineMs"]
    attempts = 1
    while attempts - 1 < case["refusals"] and case["retryUnreachable"] and attempts * retry < deadline:
        attempts += 1
    answered = attempts - 1 >= case["refusals"]
    return {"verdict": "healthy" if answered else "connection", "requests": attempts}


if __name__ == "__main__":
    request = json.load(sys.stdin)
    json.dump([verdict(request, case) for case in request["cases"]], sys.stdout)
