"""🧮️ Independent model of how a remote checkout test ends and whether its request was handed to the scheduler, written with Python's standard library only.

Reads the vectors from standard input and prints the outcome of every case. One round asks without a pin and then every Ready peer; a fleet without room for the unpinned request is not asked machine by machine; a case's last attempt stands for every further one."""
import json, sys

NEXT = {"no-idle-machine", "no-compatible-worker", "queue-timeout", "worker-policy"}


def local(reason, submitted, stage=None):
    return {"kind": "local", "reason": reason, "submitted": submitted, **({} if stage is None else {"stage": stage})}


def outcome(case, peer):
    if case.get("cut") in ("throws", "none"):
        return local("infrastructure", False)
    if case.get("digest") == "none":
        return local("unreadable-input", False)
    peers = case.get("peers", [peer])
    if not peers:
        return local("no-idle-machine", False)
    if "session" in case:
        return local(case["session"], False)
    if case.get("cancel") == "before":
        return local("cancelled", False)
    attempts, submitted, last = case["attempts"], False, None
    for index in range(1 + len(peers)):
        attempt = attempts[min(index, len(attempts) - 1)]
        upload = attempt["upload"]
        if upload == "declined":
            return local("inputs-too-large", submitted)
        if upload.startswith("timeout-"):
            return local("infrastructure", submitted, upload[len("timeout-"):])
        if upload == "cancel" or "execute" not in attempt:
            return local("cancelled", submitted)
        submitted, answer = True, attempt["execute"]
        if answer == "done":
            return {"kind": "done"}
        reason = {"lost": "infrastructure", "throws": "infrastructure", "unreadable": "infrastructure", "exit": "remote-failed-local-redo", "cancel": "cancelled"}.get(answer, answer)
        last = local(reason, True)
        if reason not in NEXT:
            return last
        if reason == "no-idle-machine" and index == 0:
            break
    if case.get("cancel") == "pause":
        return local("cancelled", submitted)
    return last


document = json.load(sys.stdin)
print(json.dumps({case["name"]: outcome(case, document["peer"]) for case in document["cases"]}))
