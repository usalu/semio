#!/usr/bin/env python3
import json, os, sys
request = json.load(sys.stdin)
with open(os.path.join(request["root"], "ordered-stream.json"), encoding="utf-8") as source:
    sys.stdout.write(source.read())
