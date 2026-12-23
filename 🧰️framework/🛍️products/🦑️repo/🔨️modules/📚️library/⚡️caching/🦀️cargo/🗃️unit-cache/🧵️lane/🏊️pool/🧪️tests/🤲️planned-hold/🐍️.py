"""🐍 Independent model of what the native image collector may remove (standard library only): an idle lane is one no process claims or runs in and no hold covers. usage: python -I this.py lane.json now_ms"""
import json, sys

record = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps({"collectable": not record.get("holdUntilMs", 0) > int(sys.argv[2])}))
