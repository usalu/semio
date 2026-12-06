"""⏱️ Time process launch through a complete MCP initialization reply with stdin open."""
from pathlib import Path
from statistics import median
import concurrent.futures
import json
import os
import subprocess
import sys
import time

binary, root = (Path(arg).resolve(strict=True) for arg in sys.argv[1:3])
message = json.dumps({"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"latency-proof","version":"1"}}}) + chr(10)
variants = {"bare":["mcp","--repo",root], "language":["--lang=en","mcp","--repo",root], "domain":["--json","mcp","--repo",root]}
samples = {name:[] for name in variants}
with concurrent.futures.ThreadPoolExecutor(max_workers=1) as pool:
    for index in range(7):
        order = list(variants)
        for name in order[index % len(order):] + order[:index % len(order)]:
            start = time.perf_counter_ns()
            with subprocess.Popen([binary,*variants[name]], cwd=root, env=dict(os.environ,SEMIO_LANGUAGE="en"),
                                  stdin=subprocess.PIPE,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True) as child:
                try:
                    child.stdin.write(message)
                    child.stdin.flush()
                    reply = pool.submit(child.stdout.readline).result(timeout=10)
                    elapsed = (time.perf_counter_ns()-start)/1e6
                    assert "tasks" in json.loads(reply)["result"]["capabilities"]
                    child.stdin.close()
                    assert child.wait(timeout=10) == 0
                finally:
                    child.kill()
                samples[name].append(elapsed)
print(json.dumps({key:{"milliseconds":values,"medianMs":median(values)} for key,values in samples.items()},indent=2))
