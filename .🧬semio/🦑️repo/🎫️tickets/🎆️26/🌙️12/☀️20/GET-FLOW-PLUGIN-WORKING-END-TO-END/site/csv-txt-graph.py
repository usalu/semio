from pathlib import Path
import json
from collections import deque

fixture = json.loads(Path(__file__).with_name("csv-txt.cases.json").read_text())["graph"]
graph = json.loads(Path("/Users/ueli/.l/3f08/x/p-16c1dec9/m/components/runs/wEqpfEj/l/unit-graph-release-00-lean.json").read_text())
units = graph["units"]
def index(name):
    found = [i for i, unit in enumerate(units) if unit["target"]["name"] == name]
    assert len(found) == 1, (name, found)
    return found[0]
root, old, leaf, excluded = map(index, (fixture["root"], fixture["old"], fixture["leaf"], fixture["excluded"]))
parents = {i for i, unit in enumerate(units) if any(edge["index"] == old for edge in unit["dependencies"])}
assert parents == {index(name) for name in fixture["parents"]}
def reachable(remove):
    todo, seen = deque([root]), {root}
    while todo:
        current = todo.popleft()
        for edge in units[current]["dependencies"]:
            child = edge["index"]
            if (current, child) not in remove and child not in seen:
                seen.add(child)
                todo.append(child)
    return seen
before = reachable(set())
cut = reachable({(parent, old) for parent in parents})
assert {old, leaf, excluded} <= before
assert old not in cut and excluded not in cut and leaf in cut
print(f"Captured graph: {len(parents)} CSV parents; virtual removal excludes TXT facade and tests; schema remains reachable")
