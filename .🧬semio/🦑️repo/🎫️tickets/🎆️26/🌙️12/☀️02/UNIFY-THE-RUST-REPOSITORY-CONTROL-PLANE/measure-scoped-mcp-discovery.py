"""📏 Compare full discovery response bytes and latency across two scoped Rust servers."""
from hashlib import sha256
import json
from pathlib import Path
from statistics import median
import subprocess
import sys
from threading import Timer
from time import perf_counter_ns

before, after, worker, workspace = sys.argv[1:]

def measure(program):
    started = perf_counter_ns()
    with subprocess.Popen([program, worker, workspace], stdin=subprocess.PIPE, stdout=subprocess.PIPE) as child:
        deadline = Timer(30, child.kill)
        deadline.start()
        request_id = 0
        def request(method, params, notification=False):
            nonlocal request_id
            message = {"jsonrpc":"2.0","method":method,"params":params}
            if not notification:
                request_id += 1
                message["id"] = request_id
            wire = json.dumps(message).encode() + b"\n"
            start = perf_counter_ns()
            child.stdin.write(wire)
            child.stdin.flush()
            if notification:
                return
            raw = child.stdout.readline()
            duration = (perf_counter_ns() - start) / 1e6
            reply = json.loads(raw)
            assert reply["id"] == request_id and "result" in reply, reply.get("error")
            return reply["result"], sha256(raw).hexdigest(), duration
        try:
            request("initialize", {"protocolVersion":"2025-11-25","capabilities":{},"clientInfo":{"name":"timing","version":"1"}})
            handshake = (perf_counter_ns() - started) / 1e6
            request("notifications/initialized", {}, True)
            samples, digests = [], []
            for cycle in range(7):
                cursor, pages = None, []
                while True:
                    values, digest, elapsed = request("tools/list", {"cursor":cursor} if cursor else {})
                    digests.append(digest)
                    pages.append(elapsed)
                    cursor = values.get("nextCursor")
                    if cursor is None:
                        break
                    assert len(pages) < 10
                samples.append(pages)
            return handshake, samples, digests
        finally:
            child.stdin.close()
            try:
                child.wait(timeout=3)
            except subprocess.TimeoutExpired:
                child.kill()
                child.wait()
            deadline.cancel()

samples = {before:[],after:[]}
cold = {before:[],after:[]}
reference = None
for order in [(before,after),(after,before),(before,after),(after,before)]:
    for binary in order:
        handshake, pages, digests = measure(binary)
        if reference is None:
            reference = digests
        assert digests == reference
        cold[binary].append([handshake, *pages[0]])
        samples[binary].extend(pages[1:])
print(json.dumps({Path(key).name: {"launches":len(cold[key]),"medianHandshakeAndFirstPagesMs":[median(column) for column in zip(*cold[key])],"warmTraversals":len(rows),"medianPageMs":[median(column) for column in zip(*rows)]} for key,rows in samples.items()}))
