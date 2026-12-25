#!/usr/bin/env python3
"""🛜️ Independent oracle of the server behind a mounted store (standard library only): the mount with the longest mount point that holds the store, when it is a network file system. usage: python3 -I 🐍️.py   prints `host port` or `-` per row of the fixture."""
import json
import os
import re

HERE = os.path.dirname(os.path.abspath(__file__))
PORTS = json.load(open(os.path.join(HERE, "..", "🧬️schema", "🔣️.json"), encoding="utf8"))["definitions"]["Policy"]["const"]["ports"]


def server(store, line):
    found = re.match(r"^(?P<source>.+?) on (?P<point>.+?) \((?P<kind>[^,)]+)", line) or re.match(r"^(?P<source>\S+) (?P<point>\S+) (?P<kind>\S+) ", line)
    if not found or found["kind"] not in PORTS or not (store == found["point"] or store.startswith(found["point"].rstrip("/") + "/")):
        return "-"
    pattern = r"^//(?:[^@/]*@)?(?P<host>[^/]+)/" if found["source"].startswith("//") else r"^(?:\[(?P<six>[^\]]+)\]|(?P<host>[^:]+)):"
    source = re.match(pattern, found["source"])
    return "{} {}".format(source.groupdict().get("six") or source["host"], PORTS[found["kind"]]) if source else "-"


for row in open(os.path.join(HERE, "🧫️fixtures", "mounts.tsv"), encoding="utf8").read().splitlines():
    print(server(*row.split("\t")[:2]))
