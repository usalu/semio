"""🧪 Verify that descendants retaining a writer cannot delay the parent command's exit."""
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import time

binary = Path(sys.argv[1]).resolve()
node = shutil.which("node")
root = Path.cwd()
env = dict(os.environ, SEMIO_LANGUAGE="en", SEMIO_WORKSPACE_ROOT=str(root), SEMIO_TOOL_NODE=node)
fixture = next(root.glob("🧰️framework/🛍️products/🦑️repo/🔨️modules/⌨️cli/🧭️repo-cli/🧰️tools/🚀️exec/🧪️tests/pipe-drain.json"))
case = json.loads(fixture.read_text())
script = """
const {spawn}=require('node:child_process');
const [hold, count] = process.argv.slice(1).map(Number);
const child=spawn(process.execPath,['-e','setTimeout(()=>{},'+hold+')'], {stdio:['ignore',1,2]});
child.unref();
process.stdout.write(Buffer.alloc(count, 97));
process.stderr.write(Buffer.alloc(count, 98));
process.exitCode=19;
"""
args = ["-e", script, str(case["holdMilliseconds"]), str(case["bytesPerStream"])]
for prefix in ([node], [str(binary), "tools", "exec", "--light", "node", "--"]):
    started = time.monotonic()
    process = subprocess.Popen([*prefix, *args], env=dict(env, SEMIO_RUN_DIRECTORY=str(fixture.parent)), stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    import threading
    streams = {}
    def drain(name, pipe):
        streams[name] = pipe.read()
    threads = [threading.Thread(target=drain, args=(name, pipe)) for name, pipe in (("stdout",process.stdout),("stderr",process.stderr))]
    for thread in threads: thread.start()
    code = process.wait()
    elapsed = time.monotonic() - started
    for thread in threads: thread.join()
    assert code == case["exitCode"] and streams["stdout"] == b"a"*case["bytesPerStream"] and streams["stderr"] == b"b"*case["bytesPerStream"]
    assert elapsed < case["maximumExitMilliseconds"]/1000, (prefix, elapsed)
    print(Path(prefix[0]).name, round(elapsed*1000), "ms", flush=True)

if os.name == "posix":
    import signal
    import socket
    grandchild = "process.on('SIGTERM',()=>{});let c=require('node:net').connect(+process.argv[1],'127.0.0.1');c.on('connect',()=>c.write('R'));setTimeout(()=>process.exit(),18000)"
    parent = "const c=require('node:child_process').spawn(process.execPath,['-e',process.argv[1],process.argv[2]],{stdio:'inherit'});setInterval(()=>{},1000);"
    with socket.socket() as server:
        server.bind(("127.0.0.1",0))
        server.listen(1)
        server.settimeout(8)
        process = subprocess.Popen([binary,"tools","exec","--light","node","--","-e",parent,grandchild,str(server.getsockname()[1])],env=env,stdout=subprocess.DEVNULL,stderr=subprocess.DEVNULL)
        with server.accept()[0] as owned:
            assert owned.recv(1)==b"R"
            process.send_signal(signal.SIGTERM)
            assert process.wait(timeout=9)==143
            owned.settimeout(1)
            assert owned.recv(1)==b"", "cancelled descendant retained its connection"
        print("cancelled orphan released its connection")
