"""🧪️ Appends the 2026-12-10 incident cases to the memory safety corpus (host numbers from the warden alarms at 07:14:10 and 07:15:42); `expect` is then written by the Python oracle."""
import json, pathlib, subprocess, sys

root = pathlib.Path(__file__).resolve().parents[8]
corpus = root / "🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity/🛡️warden/🧪️tests/🪓️memory-safety/🔣️.json"
oracle = corpus.with_name("🐍️.py")
document = json.loads(corpus.read_text(encoding="utf8"))
names = {case["name"] for case in document["cases"]}

def script(pid, megabytes, elapsed, unadmitted="refused"):
    return {"id": f"s{pid}", "pid": pid, "kind": "script", "rank": 57, "elapsedSeconds": elapsed, "megabytes": megabytes, "suspended": False, "suspendedSeconds": 0, "canSuspend": False, "canCancel": True, "admission": 512, "unadmitted": unadmitted}

incident = {"totalMegabytes": 16384, "availableMegabytes": 2992, "swapUsedMegabytes": 32352, "swapOutMegabytesPerSecond": 1.49, "compressedMegabytes": 7667, "pressure": "warn", "swapFreeMegabytes": None, "swapVolumeFreeMegabytes": 30000, "swapGrowthMegabytesPerMinute": 1100, "compressedOwnedMegabytes": 5722}
scripts = [script(10166, 1008, 59), script(8949, 1023, 189), script(10587, 645, 18), script(10600, 900, 4, "claiming")]
eval_ = {"id": "e1", "pid": 9001, "kind": "bun-eval", "rank": 53, "elapsedSeconds": 300, "megabytes": 122, "suspended": True, "suspendedSeconds": 40, "canSuspend": True, "canCancel": True, "admission": 512, "grantMegabytes": 512}
cases = [
    {"name": "2026-12-10 07:15: 32 GB swapped at warn pressure with 2992 MB available ends the refused agent scripts, youngest first, though the swap reads as not ours", "host": incident, "subjects": scripts + [eval_], "input": {"swapSustained": False}, "decision": {"level": "guard", "hold": True, "trigger": "pressure", "actions": []}},
    {"name": "2026-12-10 07:14: the hard swap line holds above the low available line (3394 MB available, 31 GB swapped, warn)", "host": {**incident, "availableMegabytes": 3394, "swapUsedMegabytes": 31043, "swapGrowthMegabytesPerMinute": 0, "swapOutMegabytesPerSecond": 4.73}, "subjects": scripts[:2], "input": {"swapSustained": False}, "decision": {"level": "guard", "hold": True, "trigger": "pressure", "actions": []}},
    {"name": "stale swap of the size of the memory at normal pressure with memory to spare ends nothing (2026-12-06 law kept)", "host": {**incident, "availableMegabytes": 9000, "swapUsedMegabytes": 17000, "swapGrowthMegabytesPerMinute": 0, "swapOutMegabytesPerSecond": 0, "pressure": "normal"}, "subjects": scripts[:2], "input": {"swapSustained": False}, "decision": {"level": "calm", "hold": False, "trigger": None, "actions": []}},
    {"name": "a script whose gate claim is still pending is queued and never a victim, even at the hard swap line", "host": incident, "subjects": [scripts[3]], "input": {"swapSustained": False}, "decision": {"level": "guard", "hold": True, "trigger": "pressure", "actions": []}},
]
added = [case for case in cases if case["name"] not in names]
document["cases"].extend(added)
corpus.write_text(json.dumps(document, indent=1, ensure_ascii=False) + "\n", encoding="utf8")
subprocess.run([sys.executable, "-I", str(oracle), "--write", str(corpus)], check=True)
for case in json.loads(corpus.read_text(encoding="utf8"))["cases"][-len(cases):]:
    print(case["name"][:70], json.dumps(case["expect"]["safety"]))
