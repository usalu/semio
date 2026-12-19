"""⏱️ Independent model of the sliced store work: a step costs a number of milliseconds; after a step the slice (the time since the slice began) is compared with the bound and, when it reached it, a turn is given and the next slice begins. Reads the cases file named by argv[1] and writes the turns of every case as a JSON list.
Das unabhängige Modell der gescheibten Speicherarbeit."""
import json
import sys


def turns(slice_ms, costs):
    clock = 0
    began = 0
    given = 0
    for cost in costs:
        clock += cost
        if clock - began >= slice_ms:
            given += 1
            began = clock
    return given


cases = json.load(open(sys.argv[1]))["cases"]
json.dump([turns(case["sliceMilliseconds"], case["costs"]) for case in cases], sys.stdout)
