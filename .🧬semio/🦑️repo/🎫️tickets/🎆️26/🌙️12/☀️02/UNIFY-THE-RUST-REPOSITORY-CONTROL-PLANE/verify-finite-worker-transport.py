"""🎛️ Compare four public finite worker transports on open, incomplete, and cancelled input."""
import concurrent.futures
import json
from pathlib import Path
import signal
import subprocess
import sys
import time

ticket = Path(__file__).resolve().parent
checkout = next(root for root in ticket.parents if (root / "Cargo.toml").is_file())
module = next(checkout.glob("🧰*/🛍*/🦑*/🔨*/📚*library"))
graph = next(module.glob("🏗*build/🕸*graph"))
documents = next(graph.glob("🕰*generations/📖*documents"))
record = next(module.glob("⚡*caching/💾*storage/🔒*enforcement/📦*budget/🕸*graph/📇*records/🧬*schema/🔣️inputs.json"))
current = json.loads(next(documents.glob("📡*worker/🔣️.json")).read_text())["definitions"]["Policy"]["const"]
pinned = json.loads(record.read_text())["definitions"]["Transport"]["const"]
projection = json.loads(next(graph.glob("🔍*projection/📡*worker/🔣️.json")).read_text())["definitions"]
general, sealed = projection["Worker"]["const"], projection["SealedCatalogue"]["const"]
ports = [(current["argument"], current["maximumMilliseconds"]), (pinned["argument"], pinned["maximumInputMilliseconds"]),
         (general["argument"], general["maximumInputMilliseconds"]), (sealed["argument"], general["maximumInputMilliseconds"])]
binary = Path(sys.argv[1]).resolve(strict=True)
cases = json.loads((documents / "🧪️tests/input-transport.json").read_text())

def verify(port):
    argument, timeout = port
    warm = subprocess.run([binary, argument], input=b"{", capture_output=True, timeout=10)
    assert warm.returncode == 2, (argument, warm.returncode)
    results = []
    for case in (row for row in cases if "worker" not in row):
        with subprocess.Popen([binary, argument], stdin=subprocess.PIPE, stdout=subprocess.PIPE, stderr=subprocess.PIPE) as child:
            try:
                child.stdin.write(case["prefix"].encode())
                child.stdin.flush()
                if not case["keepInputOpen"]:
                    child.stdin.close()
                if case["action"] == "interrupt":
                    time.sleep(0.5)
                    child.send_signal(signal.SIGINT)
                started = time.monotonic()
                bound = timeout / 1000 + 1 if case["action"] == "deadline" else 1
                status = child.wait(timeout=bound)
                assert status == case["exit"] and not child.stdout.read(), (argument, case, status)
                results.append([case["action"], status, round(time.monotonic() - started, 3)])
            finally:
                if child.poll() is None:
                    child.kill()
                child.wait()
    return argument, results

with concurrent.futures.ThreadPoolExecutor(max_workers=len(ports)) as pool:
    result = dict(pool.map(verify, ports))
(ticket/"🗑️generated/finite-worker-transport.json").write_text(json.dumps(result, indent=2))
print(result)
