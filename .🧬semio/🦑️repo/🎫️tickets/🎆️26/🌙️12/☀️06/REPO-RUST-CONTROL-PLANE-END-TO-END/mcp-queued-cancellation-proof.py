"""Verify cancellation of an accepted native MCP request while its handler is queued."""

import json
from pathlib import Path
from queue import Queue
import subprocess
from threading import Thread


def verify(binary, scratch, fixture, environment):
    rows = json.loads(fixture.read_bytes())
    release = scratch / "release-worker"
    with subprocess.Popen([binary, release, str(rows["maxHandlers"]), str(rows["maxRecentIds"])],
                          stdin=subprocess.PIPE, stdout=subprocess.PIPE, encoding="utf-8", env=environment) as peer:
        replies = Queue()
        reader = Thread(target=lambda: [replies.put(json.loads(line)) for line in peer.stdout], daemon=True)
        reader.start()

        def send(method, params, key=None):
            message = {"jsonrpc": "2.0", "method": method, "params": params}
            if key is not None:
                message["id"] = key
            peer.stdin.write(json.dumps(message) + "\n")
            peer.stdin.flush()

        try:
            send("initialize", {"protocolVersion": "2025-11-25", "capabilities": {},
                                "clientInfo": {"name": "queue", "version": "1"}}, 1)
            assert replies.get(timeout=5)["id"] == 1
            send("notifications/initialized", {})
            params = {"name": "work", "arguments": {}, "_meta": {"progressToken": 20}}
            send("tools/call", params, rows["worker"])
            assert replies.get(timeout=5)["method"] == "notifications/progress"
            send("notifications/cancelled", {"requestId": rows["unmatched"]})
            send("tools/call", params, rows["queued"])
            send("notifications/cancelled", {"requestId": rows["queued"]})
            send("tasks/list", {}, rows["readerBarrier"])
            assert replies.get(timeout=5)["id"] == rows["readerBarrier"]
            release.touch()
            responses = [replies.get(timeout=5), replies.get(timeout=5)]
            assert all(row.get("method") != "notifications/progress" for row in responses), responses
            assert any(row.get("id") == rows["worker"] and "result" in row for row in responses), responses
            cancelled = next(row for row in responses if row.get("id") == rows["queued"])
            assert cancelled["error"]["code"] == rows["cancelledCode"], cancelled
        finally:
            release.touch()
            peer.stdin.close()
            peer.wait(timeout=10)
            reader.join(timeout=1)
    print("Native stdio cancelled the queued request before its handler started", flush=True)
