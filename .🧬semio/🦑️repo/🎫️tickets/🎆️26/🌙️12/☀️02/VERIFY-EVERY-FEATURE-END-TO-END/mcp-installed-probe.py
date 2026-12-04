from pathlib import Path
from queue import Queue, Empty
from threading import Thread
import json
import shutil
import subprocess
import time

root = Path.cwd()
generated = Path(__file__).resolve().parent / "🗑️generated"
folder = generated / "mcp-probe-folder"
folder.mkdir(parents=True, exist_ok=True)
repo = shutil.which("repo")
if repo is None:
    raise RuntimeError("repo executable required")
child = subprocess.Popen([repo, "./📜️script.ts", "dev", "mcp", "stdio", "os", "--folder", str(folder), "--scopes", "workspace.read"], cwd=root, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE, text=True, encoding="utf-8", errors="replace", bufsize=1)
responses, diagnostics = Queue(), []
def read_output():
    for line in child.stdout:
        try:
            responses.put(json.loads(line))
        except json.JSONDecodeError:
            diagnostics.append("non-JSON stdout: " + line[:500])
def read_errors():
    for line in child.stderr:
        diagnostics.append(line.rstrip()[:500])
Thread(target=read_output, daemon=True).start()
Thread(target=read_errors, daemon=True).start()
def send(message):
    child.stdin.write(json.dumps(message, separators=(",", ":")) + "\n")
    child.stdin.flush()
def receive(identifier):
    deadline = time.monotonic() + 45
    while time.monotonic() < deadline:
        try:
            result = responses.get(timeout=min(1, max(0.01, deadline-time.monotonic())))
        except Empty:
            if child.poll() is not None:
                break
            continue
        if result.get("id") == identifier:
            return result
    raise RuntimeError(f"No response for {identifier}; exit={child.poll()}, stderr={diagnostics[-8:]}")
try:
    send({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-03-26","capabilities":{},"clientInfo":{"name":"ticket-probe","version":"1"}}})
    initialized = receive(1)
    send({"jsonrpc":"2.0","method":"notifications/initialized"})
    send({"jsonrpc":"2.0","id":2,"method":"tools/list","params":{}})
    tools = receive(2)
    instructions = initialized.get("result", {}).get("instructions", "")
    print(json.dumps({"serverInfo":initialized.get("result", {}).get("serverInfo"),"protocolVersion":initialized.get("result", {}).get("protocolVersion"),"replacementCount":instructions.count("\ufffd"),"containsGermanUmlaut":"ä" in instructions,"tools":tools,"stderr":diagnostics[-4:]},ensure_ascii=True))
finally:
    child.stdin.close()
    try:
        child.wait(timeout=15)
    except subprocess.TimeoutExpired:
        child.terminate()
        child.wait(timeout=10)
    print("launcher exit", child.returncode)
