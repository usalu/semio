"""🛑 Verify active copy and held request cancellation on a real fused batch actor."""
from pathlib import Path
import json
import os
import signal
import subprocess
import sys
import tempfile
import time

binary, scratch, schema = map(Path, sys.argv[1:])
wire = json.loads(schema.read_bytes())["definitions"]
command = [binary, wire["Protocol"]["const"]["argument"]]
version = wire["Request"]["properties"]["version"]["const"]
with tempfile.TemporaryDirectory(dir=scratch, prefix="fcc-") as raw:
    root = Path(raw)
    source, target = root/"s", root/"t"
    source.mkdir()
    target.mkdir()
    seed = root/"seed"
    content = b"stable snapshot input" * 32768
    seed.write_bytes(content)
    names = [f"p{i:04}" for i in range(wire["Protocol"]["const"]["maximumFiles"])]
    for name in names:
        os.link(seed, source/name)
    actor = subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE)
    try:
        actor.stdin.write(json.dumps(dict(version=version, source=str(source), target=str(target), paths=names, retries=3)).encode())
        actor.stdin.close()
        actor.stdin = None
        deadline = time.monotonic()+15
        while not (target/names[0]).exists():
            assert time.monotonic()<deadline and actor.poll() is None, "Actor exited before publication witness"
            time.sleep(.0005)
        started = time.monotonic()
        actor.send_signal(signal.SIGTERM)
        output, error = actor.communicate(timeout=10)
        latency = (time.monotonic()-started)*1000
        assert actor.returncode==130 and not output, (actor.returncode,output,error)
        leaves = list(target.iterdir())
        assert 0<len(leaves)<len(names)
        for file in leaves:
            assert file.name in names and file.read_bytes()==content
        print(json.dumps({"activeCopyCancellationMs":latency, "published":len(leaves), "privateStages":0, "exit":130}))
    finally:
        if actor.poll() is None:
            actor.kill()
            actor.wait()

    with subprocess.Popen(command, stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as held:
        try:
            held.stdin.write(b"{")
            held.stdin.flush()
            time.sleep(.15)
            started=time.monotonic()
            held.send_signal(signal.SIGINT)
            assert held.wait(timeout=3)==130 and not held.stdout.read()
            print(json.dumps({"heldRequestCancellationMs":(time.monotonic()-started)*1000, "exit":130}))
        finally:
            if held.poll() is None:
                held.kill()
                held.wait()
