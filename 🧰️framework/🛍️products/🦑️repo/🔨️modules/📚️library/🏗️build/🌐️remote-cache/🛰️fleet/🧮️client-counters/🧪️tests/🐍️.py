"""🧮️ Independent model of what one answer of the cache server counts as on the client: the path must be `[/<instance>]/ac/<digest>`, `[/<instance>]/cas/<digest>` (Bazel) or `[/<instance>]/v1/cache/<hash>` (Nx), nothing else is a cache access; a status of 0 (no answer), 401, 403, 429, 502, 503, 504 or 507 is a refusal with a reason (unauthorized, forbidden, throttled, busy, full, gateway, timeout for no answer after a TimeoutError, unreachable for no other answer); otherwise a read with 2xx is a hit and with 404 a miss, a write with 409 a conflict and with 2xx a put; anything else is not counted. Reads {"cases": [{url, method, status}]} from stdin and writes {"results": [...]}.
Der unabhängige Rechner dessen, was eine Antwort des Cache-Servers beim Client zählt."""
import json
import sys
from urllib.parse import urlparse

REFUSING = {0, 401, 403, 429, 502, 503, 504, 507}


def reason(status, failure, refusal=None):
    if status == 503 and refusal == "volume-healing":
        return "healing"
    if status == 0:
        return "timeout" if failure == "TimeoutError" else "unreachable"
    return {401: "unauthorized", 403: "forbidden", 429: "throttled", 503: "busy", 507: "full", 502: "gateway", 504: "gateway"}[status]


MISSES = ("new", "evicted", "stale")


def classify(url, method, status, failure=None, miss=None, refusal=None):
    try:
        parsed = urlparse(url)
        if not parsed.scheme or not parsed.netloc:
            return None
        parts = parsed.path.split("/")[1:]
    except ValueError:
        return None
    kind = None
    for at in range(0, min(1, len(parts) - 1) + 1):
        if kind is not None:
            break
        head = parts[at]
        second = parts[at + 1] if at + 1 < len(parts) else None
        third = parts[at + 2] if at + 2 < len(parts) else None
        if head in ("ac", "cas") and second is not None and third is None and len(parts) == at + 2:
            kind = head
        elif head == "v1" and second == "cache" and third is not None and len(parts) == at + 3:
            kind = "nx"
    if kind is None:
        return None
    read = method in ("GET", "HEAD")
    write = method in ("PUT", "POST")
    if status in REFUSING:
        return {"kind": kind, "outcome": "refused", "reason": reason(status, failure, refusal)}
    if read and 200 <= status < 300:
        return {"kind": kind, "outcome": "hits"}
    if read and status == 404:
        found = {"kind": kind, "outcome": "misses"}
        if kind == "ac" and miss in MISSES:
            found["miss"] = miss
        return found
    if write and status == 409:
        return {"kind": kind, "outcome": "conflicts"}
    if write and 200 <= status < 300:
        return {"kind": kind, "outcome": "puts"}
    return None


payload = json.load(sys.stdin)
json.dump({"results": [classify(case["url"], case["method"].upper(), case["status"], case.get("failure"), case.get("miss"), case.get("refusal")) for case in payload["cases"]]}, sys.stdout)
