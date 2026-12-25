"""🪨️ Reads `cargo metadata` on stdin and prints the few library crates whose build covers every local dependency of the wfc component that no wfc crate is below."""
import json
import sys

meta = json.load(sys.stdin)
by = {p["id"]: p for p in meta["packages"]}
nodes = {n["id"]: n for n in meta["resolve"]["nodes"]}
edges = {i: [d["pkg"] for d in n["deps"] if any(k["kind"] != "dev" for k in d["dep_kinds"])] for i, n in nodes.items()}
normal = {i: [d["pkg"] for d in n["deps"] if any(k["kind"] is None for k in d["dep_kinds"])] for i, n in nodes.items()}
seen, todo = set(), [i for i, p in by.items() if p["name"] == "semio-hub-wfc-component"]
while todo:
    i = todo.pop()
    if i not in seen:
        seen.add(i)
        todo += edges[i]
sys.setrecursionlimit(20000)
memo = {}


def wfc(i):
    if i not in memo:
        memo[i] = False
        memo[i] = "/🔌️plugins/🀄️wfc/" in by[i]["manifest_path"] or by[i]["name"].startswith("semio-hub-wfc") or any(wfc(d) for d in edges[i])
    return memo[i]


stable = {i for i in seen if not by[i]["source"] and not wfc(i)}
used = {d for i in stable for d in normal[i]}
print("\n".join(sorted(by[i]["name"] for i in stable - used if any(set(t["kind"]) & {"lib", "rlib"} for t in by[i]["targets"]))))
