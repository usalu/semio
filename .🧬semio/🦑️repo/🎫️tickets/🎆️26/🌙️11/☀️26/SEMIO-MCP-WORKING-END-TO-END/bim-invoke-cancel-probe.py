import base64
import json
import os
import queue
import subprocess
import sys
import threading
import time
import uuid
from pathlib import Path

def is_revision_entry(message, token):
    params = message.get("params", {})
    return message.get("method") == "notifications/progress" and params.get("progressToken") == token and params.get("message") == "reading-document"

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[6]
GENERATED = HERE / "🗑️generated"
GENERATED.mkdir(exist_ok=True)
BINARY = os.environ["NATIVE_BINARY"]
MODEL_ENV = json.loads(Path(os.environ["NATIVE_ENV"]).read_text())
FOLDER = Path(os.environ["PROBE_FOLDER"]).resolve()
assert FOLDER.is_dir()
args = json.loads((ROOT / ".mcp.json").read_text())["mcpServers"]["semio"]["args"]
def setting(name):
    return args[args.index(name) + 1]
policy = str(Path(setting("--operation-policy")).parent / "🏛️host-driver-policy.json")
command = [BINARY, "stdio", "--folder", str(FOLDER), "--scopes", setting("--scopes"), "--operation-policy", setting("--operation-policy"), "--host-driver-policy", policy]
env = dict(os.environ, **MODEL_ENV, S_AGENT_BRIDGE_DIR=str(FOLDER / "bridge"))
lines = queue.Queue()
log_path = GENERATED / "bim-invoke-cancel-stderr.log"
with log_path.open("w") as log:
    process = subprocess.Popen(command, cwd=ROOT, env=env, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=log, text=True, bufsize=1)
    threading.Thread(target=lambda: [lines.put(line) for line in process.stdout], daemon=True).start()
    deadline = time.monotonic() + int(os.environ.get("PROBE_TIMEOUT_SECONDS", "1800"))
    def send(message):
        process.stdin.write(json.dumps(message) + "\n")
        process.stdin.flush()
    def receive():
        remaining = deadline - time.monotonic()
        if remaining <= 0:
            raise TimeoutError("probe timed out")
        try:
            return json.loads(lines.get(timeout=remaining))
        except queue.Empty:
            raise TimeoutError("probe timed out")
    def call(request_id, name, arguments):
        send({"jsonrpc":"2.0", "id":request_id, "method":"tools/call", "params":{"name":name,"arguments":arguments}})
        while True:
            message = receive()
            if message.get("id") == request_id:
                assert not message.get("error") and not message["result"].get("isError"), (name, message)
                return message["result"]["structuredContent"]
    try:
        send({"jsonrpc":"2.0", "id":0, "method":"initialize", "params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"bim-invoke-cancel-probe","version":"1"}}})
        while True:
            initialized = receive()
            if initialized.get("id") == 0:
                assert "result" in initialized
                break
        send({"jsonrpc":"2.0","method":"notifications/initialized"})
        call(1, "context_resolve", {"locale":"en"})
        artifact = "bim-invoke-cancel-" + uuid.uuid4().hex
        created = call(2, "artifact_create", {"artifactId":artifact,"kind":"s.bim.model"})
        assert created["status"] == "SUCCEEDED" and created["pluginId"] == "bim" and created["appId"] == "s.bim.model@1/*#editor"
        opened = call(3, "artifact_open", {"artifactId":artifact})
        assert opened["artifactId"] == artifact
        capability = "bim.s.bim.model@1/*#editor.cmd.analyseModel"
        prepare = {"capabilityId":capability,"target":{"artifactRef":artifact,"pluginId":"bim","appId":"s.bim.model@1/*#editor"},"input":{},"context":{"locale":"en","terminology":"native"}}
        prepared = call(4, "action_prepare", prepare)
        assert prepared["capabilityId"] == capability and prepared["preparedHandle"]
        before = call(5, "artifact_snapshot", {"artifactId":artifact})
        assert before["artifactId"] == artifact
        token = "invoke-boundary-" + uuid.uuid4().hex
        request_id = 6
        send({"jsonrpc":"2.0","id":request_id,"method":"tools/call","params":{"name":"action_invoke","arguments":{"preparedActionHandle":prepared["preparedHandle"]},"_meta":{"progressToken":token}}})
        observed = False
        while True:
            message = receive()
            if message.get("id") == request_id:
                raise AssertionError("invoke completed before its revision-read boundary was observed")
            if is_revision_entry(message, token):
                observed = True
                send({"jsonrpc":"2.0","method":"notifications/cancelled","params":{"requestId":request_id,"reason":"revision-read cancellation probe"}})
                break
        while True:
            message = receive()
            if message.get("id") == request_id:
                reply = message.get("result", {})
                detail = reply.get("structuredContent", {})
                assert reply.get("isError") and detail.get("code") == "CANCELLED", message
                break
        after = call(7, "artifact_snapshot", {"artifactId":artifact})
        assert after["artifactId"] == artifact
        before_content = before["untrusted"]["content"]
        after_content = after["untrusted"]["content"]
        for key in ("packBase64", "sprBase64"):
            assert base64.b64decode(before_content[key], validate=True) == base64.b64decode(after_content[key], validate=True) != b""
        post = call(8, "action_prepare", prepare)
        assert post["capabilityId"] == capability and post["expectedRevision"] == prepared["expectedRevision"]
        print(json.dumps({"outcome":"PASS","boundary":"invoke revision-read entry","artifactId":artifact,"cancelled":observed,"snapshotUnchanged":True,"revisionUnchanged":True}))
    finally:
        if process.stdin and not process.stdin.closed:
            process.stdin.close()
        try:
            process.wait(timeout=5)
        except subprocess.TimeoutExpired:
            process.terminate()
            try:
                process.wait(timeout=5)
            except subprocess.TimeoutExpired:
                process.kill()
                process.wait()
