#!/usr/bin/env python3
"""A stand-in installed `repo`: names itself as a launcher, and on any other call replaces itself exactly when the reinstall policy beside it lets a stale binary do so (it leaves the file `installed`)."""
import json
import os
import pathlib
import sys

here = pathlib.Path(__file__).parent
if sys.argv[1:] == ["--version"]:
    print("repo launcher 99.0.0 (contract 1)")
    sys.exit(0)
policy = json.loads((here / "policy.json").read_text(encoding="utf-8"))
if os.environ.get(policy["optOut"]) != policy["optOutValue"] and int(os.environ.get(policy["attempted"]) or 0) < policy["maximumHandoffs"]:
    (here / "installed").write_text(" ".join(policy["install"]), encoding="utf-8")
