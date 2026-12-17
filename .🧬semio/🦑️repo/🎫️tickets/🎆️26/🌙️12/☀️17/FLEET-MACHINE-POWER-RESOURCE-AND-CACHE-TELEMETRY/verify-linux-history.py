"""🔎 Compare an admitted Linux gate command before and after a service restart."""

import argparse
import hashlib
import json
import os
import re
import socket
import stat
from pathlib import Path


def ask(socket_path, request):
    with socket.socket(socket.AF_UNIX, socket.SOCK_STREAM) as client:
        client.settimeout(15)
        client.connect(str(socket_path))
        client.sendall((json.dumps(request) + "\n").encode())
        with client.makefile("rb") as response:
            answer = json.loads(response.readline())
    if answer.get("ok") is not True:
        raise ValueError(f"{request['op']} refused: {answer}")
    return answer["value"]


def mode(path):
    return stat.S_IMODE(path.stat().st_mode)


def read_evidence(service, mesh, socket_path, command_id):
    identity = ask(socket_path, {"op": "identity"})
    status = ask(socket_path, {"op": "status", "limit": 200})
    row = next(row for row in status["activity"] if row["id"] == command_id)
    record = ask(socket_path, {"op": "transcript", "id": command_id, "purpose": "view"})
    path = mesh / "gate-transcripts" / f"{command_id}.json"
    stored_bytes = path.read_bytes()
    stored = json.loads(stored_bytes)
    stdout, stderr = (record[channel].encode("utf-8") for channel in ("stdout", "stderr"))
    answer = json.loads(stdout)
    checks = {
        "serviceSocketPrivate": mode(socket_path) == 0o600 and mode(service) == 0o700,
        "transcriptPrivate": mode(path) == 0o600 and mode(path.parent) == 0o700,
        "matchingHistory": row["capture"] == "present" and all(row[key] == record[key] for key in ("id", "atMs", "durationMs", "exitCode", "peer")),
        "matchingOutput": stdout == stored["stdout"].encode("utf-8") and stderr == stored["stderr"].encode("utf-8"),
        "validPing": answer.get("verb") == row["verb"] == "ping" and answer.get("ok") is True and row["exitCode"] == 0,
        "orderedTiming": record["finishedAtMs"] >= record["atMs"] and record["durationMs"] >= 0,
    }
    if not all(checks.values()):
        raise ValueError(f"History checks failed: {checks}")
    return {
        "servicePid": identity["pid"],
        "stable": {
            "origin": identity["origin"], "implementation": identity["implementation"],
            "row": row, "recordSha256": hashlib.sha256(stored_bytes).hexdigest(),
            "stdoutSha256": hashlib.sha256(stdout).hexdigest(), "stderrSha256": hashlib.sha256(stderr).hexdigest(),
        },
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("command_id")
    parser.add_argument("--before", type=Path)
    args = parser.parse_args()
    if not re.fullmatch(r"[a-f0-9]{32}", args.command_id):
        parser.error("a 32-digit hexadecimal gate command ID is required")
    data = Path(os.environ.get("XDG_DATA_HOME") or Path.home() / ".local" / "share")
    service = Path(os.environ.get("SEMIO_WORKER_STATUS_DIR") or data / "semio" / "fleet" / "worker-status")
    mesh = Path(os.environ.get("SEMIO_FLEET_MESH_DIR") or Path.home() / ".local" / "share" / "semio" / "fleet" / "mesh")
    socket_path = Path(os.environ.get("SEMIO_WORKER_STATUS_SOCKET") or service / "status.sock")
    result = read_evidence(service, mesh, socket_path, args.command_id)
    if args.before is not None:
        before = json.loads(args.before.read_bytes())
        if before["servicePid"] == result["servicePid"] or before["stable"] != result["stable"]:
            raise ValueError("Expected a new service PID with identical history, output, identity and timing")
    print(json.dumps(result, sort_keys=True))


if __name__ == "__main__":
    main()
