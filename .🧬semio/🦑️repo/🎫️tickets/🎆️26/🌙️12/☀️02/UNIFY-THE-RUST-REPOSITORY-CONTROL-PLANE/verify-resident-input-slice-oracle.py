"""🧪️ Independent scope, reference and output law for a resident Inputs slice."""

from copy import deepcopy
import hashlib
import json
from pathlib import Path
import sys

corpus = json.loads(Path(sys.argv[1]).read_bytes())
for row in corpus["rows"]:
    change = row["change"]
    graph = deepcopy(corpus["graph"])
    selected = graph["admission"]["selection"]
    owner, target, *configuration = row["target"].split(":")
    request = {"project": owner, "target": target}
    if configuration:
        request["configuration"] = configuration[0]
    if change == "configuration":
        selected["tasks"][0]["configuration"] = "dev"
    if change == "all":
        selected = {"kind": "all"}
    if change == "owners":
        selected = {"kind": "owners", "projects": ["app"], "exclude": []}
    if change == "compound":
        selected["tasks"].append({"project": "lib", "target": "build"})
    if change == "dependencies":
        selected["excludeDependencies"] = False
    if change in ("external-edge", "missing-external-source"):
        graph["externalNodes"] = corpus["externalNodes"]
        source = "npm:outside" if change == "external-edge" else "npm:missing"
        graph["dependencies"].append({"source": source, "target": "app", "type": "static"})
    if change == "bad-name":
        graph["projects"]["lib"]["name"] = "wrong"
    if change == "bad-root":
        graph["projects"]["lib"]["root"] = "app"
    if change == "bad-edge":
        graph["dependencies"][0]["target"] = "missing"
    if change == "missing":
        del graph["admission"]
    else:
        graph["admission"]["selection"] = selected
    source = json.dumps({"graph": graph}, separators=(",", ":")).encode()
    expected_hash = "f" * 64 if change == "wrong-hash" else hashlib.sha256(source).hexdigest()
    expected_size = len(source) + (change == "wrong-size")
    projects = graph["projects"]
    names = all(name == project["name"] for name, project in projects.items())
    roots = len({project["root"] for project in projects.values()}) == len(projects)
    endpoints = projects.keys() | graph.get("externalNodes", {}).keys()
    complete_edges = all(set((edge["source"], edge["target"])) <= endpoints for edge in graph["dependencies"])
    eligible = (change != "cancelled" and len(source) == expected_size
                and hashlib.sha256(source).hexdigest() == expected_hash
                and graph.get("admission", {}).get("selection") ==
                    {"kind": "tasks", "tasks": [request], "excludeDependencies": True}
                and names and roots and complete_edges)
    assert eligible == row["accept"], row["id"]
    if eligible:
        project = projects[owner]
        inputs = project["targets"][target]["inputs"]
        result = [{"kind": "file", "exclude": False, "pattern": inputs[0].replace("{projectRoot}", project["root"])},
                  {"kind": "environment", "name": inputs[1]["env"]}]
        assert result == corpus["expected"], row["id"]
print(json.dumps({"vectors": len(corpus["rows"])}))
