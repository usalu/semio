"""🧮️ Independent model of the lease rule of the content store: per digest and holding action the latest line (by its time; equal times keep the later expiry), a scheduler's operation lease (`op-<action>`) as written, a requester's lease at most `requester` after it was taken and never past the operation lease of the same action once that is not older than the row, then the latest expiry over the actions. Reads {"requester", "lines"} from stdin and writes {"leases"}: digest -> expiry for every digest with an expiry above zero.
Der unabhängige Rechner der Leihregel des Inhaltsspeichers."""
import json
import sys


def leases(requester, lines):
    held = {}
    for row in lines:
        key = (row["d"], row.get("h", ""))
        at = row.get("a", 0)
        old = held.get(key)
        if old is None or at > old[0]:
            held[key] = (at, row["u"])
        elif at == old[0]:
            held[key] = (old[0], max(old[1], row["u"]))
    out = {}
    for (digest, action), (at, until) in held.items():
        if action.startswith("op-"):
            bound = until
        else:
            bound = min(until, at + requester)
            operation = held.get((digest, "op-" + action)) if action != "" else None
            if operation is not None and operation[0] >= at:
                bound = min(bound, operation[1])
        if bound > out.get(digest, 0):
            out[digest] = bound
    return {digest: until for digest, until in out.items() if until > 0}


request = json.load(sys.stdin)
json.dump({"leases": [leases(request["requester"], case) for case in request["cases"]]}, sys.stdout)
