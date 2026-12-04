import json
import sys

fixture = json.load(sys.stdin)
maximum = fixture["maximum"]
finished = [dict(index=position + 1, running=False, **sample) for position, sample in enumerate(fixture["finished"])]
current = dict(index=len(finished) + 1, **fixture["running"])
recent = list(reversed(finished))
print(json.dumps({
    "finished": recent[:maximum],
    "running": ([dict(current, running=True)] + recent)[:maximum],
    "after": ([dict(current, running=False)] + recent)[:maximum],
}))
