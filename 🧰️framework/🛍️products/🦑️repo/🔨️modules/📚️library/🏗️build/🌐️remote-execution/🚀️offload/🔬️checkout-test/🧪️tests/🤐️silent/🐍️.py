#!/usr/bin/env python3
"""🐍️ Independent oracle: which attestations of a store folder say that their machine publishes nothing."""
import datetime
import json
import pathlib
import sys

root, now = pathlib.Path(sys.argv[1]), datetime.datetime.fromtimestamp(int(sys.argv[2]) / 1000, datetime.timezone.utc)
silent = []
for path in sorted(root.glob("v1/origins/*/attest.json")):
    try:
        value = json.loads(path.read_text("utf-8"))
        written = datetime.datetime.fromtimestamp(value["wallMs"] / 1000, datetime.timezone.utc)
        if value["publishGround"] != "ok" and now - written <= datetime.timedelta(days=1):
            silent.append(path.parent.name)
    except (ValueError, KeyError, TypeError):
        pass
print(json.dumps(silent))
