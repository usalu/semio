"""🐍 Independent model of the durable handoff: each holder is flushed on its own, a failing one never stops the next, absent ones are skipped; answers how many flushed. Standard library only."""
import json
import sys

d = json.load(sys.stdin)
print(json.dumps([sum(1 for h in c["holders"] if h == "ok") for c in d["cases"]]))
