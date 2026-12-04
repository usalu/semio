"""🧪 Keep an actual paired MCP reader alive across native-only activation."""
from pathlib import Path
import hashlib
import json
import os
import select
import shutil
import subprocess
import sys

root, candidate, scratch = map(Path, sys.argv[1:])
assert not scratch.exists()
actual = Path.home()/".local"
isolated = scratch/".local"
source = actual/"share/semio/repo"
target = isolated/"share/semio/repo"
target.mkdir(parents=True)
(isolated/"bin").mkdir()
keys = set()
for name in ["current.json", "dispatch.json"]:
    shutil.copy2(source/name,target/name)
    keys.add(json.loads((source/name).read_text())["generation"])
for key in keys:
    shutil.copytree(source/"g"/key,target/"g"/key)
stable = isolated/"bin/repo"
shutil.copy2(actual/"bin/repo",stable)
old = json.loads((target/"current.json").read_text())["generation"]
previous = target/"g"/old/"repo-build"
previous_hash = hashlib.sha256(previous.read_bytes()).hexdigest()
environment = {**os.environ,"HOME":str(scratch),"XDG_DATA_HOME":str(isolated/"share"),
               "SEMIO_RUNTIME_CACHE":str(root/".cache/b/t/m"),"SEMIO_LANGUAGE":"en",
               "SEMIO_BUILD_MODE":"release","REPO_MCP_BIN":str(candidate)}
reader = subprocess.Popen([stable,"mcp","codex","--repo",root],cwd=root,env=environment,
                          stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.DEVNULL,text=True)

def send(body):
    reader.stdin.write(json.dumps({"jsonrpc":"2.0",**body})+"\n")
    reader.stdin.flush()

def receive(id):
    assert select.select([reader.stdout],[],[],20)[0], "old MCP reader did not respond"
    response = json.loads(reader.stdout.readline())
    assert response.get("id")==id and "error" not in response,response
    return response["result"]

try:
    send({"id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"original-reader","version":"1"}}})
    receive(1)
    send({"method":"notifications/initialized"})
    send({"id":2,"method":"tools/list","params":{}})
    before = receive(2)
    driver = Path(__file__).with_name("verify-warm-installer.ts")
    subprocess.run([candidate,"tools","exec","--light","bun","--",driver,root,"upgrade"],cwd=root,env=environment,check=True,timeout=60)
    selected = json.loads((target/"current.json").read_text())["generation"]
    assert selected!=old
    assert hashlib.sha256(previous.read_bytes()).hexdigest()==previous_hash
    assert not (target/"g"/selected/"repo-build").exists()
    send({"id":3,"method":"tools/list","params":{}})
    assert receive(3)==before
    message=subprocess.check_output([stable,"--help"],cwd=root,env=environment,text=True)
    assert "Usage:" in message
    print("The original paired MCP process answered unchanged after the stable entry activated the native-only release")
finally:
    reader.stdin.close()
    try:
        reader.wait(timeout=10)
    except subprocess.TimeoutExpired:
        reader.terminate()
        reader.wait(timeout=10)
