"""🔬 Independent check of the live worker status service: a plain-socket client (no shared code) reads the newest captured gate command over the local interface, compares its transcript byte for byte with the owner-only file, and prints the identity and timing so a run after a service restart can be compared."""
import json
import os
import socket
import stat
import sys

home = os.path.expanduser("~/Library/Application Support/semio/fleet")
sock_path = os.path.join(home, "worker-status", "status.sock")


def ask(request):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(15)
        client.connect(sock_path)
        client.sendall((json.dumps(request) + "\n").encode())
        data = b""
        while not data.endswith(b"\n"):
            chunk = client.recv(65536)
            if not chunk:
                break
            data += chunk
    return json.loads(data.split(b"\n", 1)[0])


identity = ask({"op": "identity"})["value"]
status = ask({"op": "status", "limit": 200})["value"]
row = next(row for row in status["activity"] if row["capture"] == "present")
record = ask({"op": "transcript", "id": row["id"], "purpose": "view"})["value"]
path = os.path.join(home, "mesh", "gate-transcripts", row["id"] + ".json")
on_disk = json.loads(open(path, "rb").read())
answer = json.loads(record["stdout"])
checks = {
    "row-matches-record": row["atMs"] == record["atMs"] and row["durationMs"] == record["durationMs"] and row["exitCode"] == record["exitCode"] and row["peer"] == record["peer"],
    "stdout-bytes-equal-file": record["stdout"].encode() == on_disk["stdout"].encode() and record["stderr"].encode() == on_disk["stderr"].encode(),
    "stdout-is-one-json-line": record["stdout"].endswith("\n") and record["stdout"].count("\n") == 1,
    "answer-verb-matches": answer.get("verb") == row["verb"] and answer.get("ok") is (row["state"] == "succeeded"),
    "transcript-owner-only": stat.S_IMODE(os.stat(path).st_mode) == 0o600 and stat.S_IMODE(os.stat(os.path.dirname(path)).st_mode) == 0o700,
    "timing-ordered": record["finishedAtMs"] >= record["atMs"] and record["durationMs"] >= 0,
}
print(json.dumps({"servicePid": identity["pid"], "implementation": identity["implementation"], "client": identity["client"], "origin": identity["origin"],
                  "row": row, "stdoutBytes": len(record["stdout"].encode()), "components": status["components"], "checks": checks}, sort_keys=True))
sys.exit(0 if all(checks.values()) else 1)
