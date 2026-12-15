#!/usr/bin/env python3
"""Independent model of the miss classification: an insertion-ordered memory of the most recent dropped keys (a key dropped again moves to the end), and the closed answer for a lookup. Prints one JSON line per case."""
import json, sys
from collections import OrderedDict
doc = json.load(open(sys.argv[1]))
for case in doc["cases"]:
    memory = OrderedDict()
    for key in case["steps"]:
        memory.pop(key, None)
        memory[key] = True
        while len(memory) > doc["limit"]:
            memory.popitem(last=False)
    if case["present"] and not case["blobGone"]:
        answer = None
    elif case["present"] and case["blobGone"]:
        answer = "stale"
    else:
        answer = "evicted" if case["ask"] in memory else "new"
    print(json.dumps({"label": case["label"], "reason": answer}))
