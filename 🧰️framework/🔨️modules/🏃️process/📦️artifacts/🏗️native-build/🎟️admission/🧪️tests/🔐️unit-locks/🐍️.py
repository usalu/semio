#!/usr/bin/env python3
"""🔐️ Independent oracle of the unit lock rule (standard library only). Contract modelled: only the build directory `<cache root>/l/<lane>` is private to one Cargo process; a wait is given up only when it reached the bound and another build can wait for the unit locks. usage: python3 -I 🐍️.py   prints {"cases": [waiterPossible], "waits": [givesUp]}."""
import json
import os
import posixpath

FIXTURE = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "🔣️.json"), encoding="utf8"))


def waiter_possible(environment):
    root, lane, build = (environment.get(name) for name in ("SEMIO_UNIT_CACHE_ROOT", "SEMIO_UNIT_CACHE_LANE", "CARGO_BUILD_BUILD_DIR"))
    return not (root and lane and build and posixpath.normpath(build) == posixpath.join(root, "l", lane))


print(json.dumps({"cases": [waiter_possible(row["environment"]) for row in FIXTURE["cases"]], "waits": [row["waiterPossible"] and row["waitedSeconds"] >= FIXTURE["boundSeconds"] for row in FIXTURE["waits"]]}))
