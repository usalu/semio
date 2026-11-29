"""Independent oracle: an interactive stream passes a batch head only until the head has aged; from then on the head is admitted the first second the room fits it, and nothing is admitted ahead of it."""
import json
import sys

f = json.load(open(sys.argv[1]))
room = f["totalMegabytes"] - f["foreignMegabytes"] - f["floorMegabytes"]
need, size, every, run = f["head"]["megabytes"], f["stream"]["megabytes"], f["stream"]["arrivalEverySeconds"], f["stream"]["runSeconds"]


def admitted_at(aging):
    live = [(end, size) for end in f["stream"]["initialEndSeconds"]]
    queue = []
    for second in range(0, f["horizonSeconds"], f["stepSeconds"]):
        live = [row for row in live if row[0] > second]
        if second % every == 0:
            queue.append(second)
        free = room - sum(row[1] for row in live)
        if second >= aging:
            if free >= need:
                return second
            continue
        for arrival in list(queue):
            if free >= size:
                queue.remove(arrival)
                live.append((second + run, size))
                free -= size
        if free >= need:
            return second
    return None


print(json.dumps({"agedAtSecond": admitted_at(f["agingSeconds"]), "neverAgedAtSecond": admitted_at(10**9)}))
