"""Use actual stdio to check that a failed reply cancels an overlapping request."""

import json
from queue import Queue
import subprocess
from threading import Thread


def verify(binary, scratch, fixture, environment):
    case = json.loads(fixture.read_bytes())
    with subprocess.Popen([binary, str(case["brokenReplyId"])], cwd=scratch, stdin=subprocess.PIPE,
                          stdout=subprocess.PIPE, encoding="utf-8", env=environment) as peer:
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
                                "clientInfo": {"name": "pipe", "version": "1"}}, 1)
            assert replies.get(timeout=5)["id"] == 1
            send("notifications/initialized", {})
            send("tools/call", {"name": "work", "_meta": {"progressToken": 20}}, case["activeId"])
            assert replies.get(timeout=5)["method"] == "notifications/progress"
            send("ping", {}, case["brokenReplyId"])
            reply = replies.get(timeout=5)
            assert reply["id"] == case["activeId"] and reply.get("error", {}).get("code") == case["cancelledCode"], reply
        finally:
            peer.stdin.close()
            peer.wait(timeout=5)
            reader.join(timeout=1)
    print("Python verified active native request cancellation after its peer reply pipe failed", flush=True)
