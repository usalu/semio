"""🐍️ Independent Python oracle (standard library only) of a head of the line under a stream of smaller requests. Contract modelled, not the implementation: the head starts as soon as it fits the free memory. Behind it a request starts when it fits the free memory and either the head has not yet held the line (`bypassMilliseconds`), or, from `deadlineBatchMilliseconds` on, it fits beside the head once every run has ended (the runs admitted since the head arrived stay counted), or the head is far from starting, has not waited `starvedMilliseconds` and fewer than `maximumBypasses` of the runs admitted since it arrived are running. `python3 🐍️.py` prints when the head starts (null: never within the run) and how many requests started while it waited."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))
POLICY = json.load(open(os.environ["POLICY"], encoding="utf-8"))["hostCapacity"]


def run():
    mem, wait = POLICY["memory"], POLICY["wait"]
    total, unmanaged, head, stream, tick = FIX["totalMegabytes"], FIX["unmanagedMegabytes"], FIX["headMegabytes"], FIX["stream"], FIX["tickSeconds"]
    floor = max(mem["floorMinimumMegabytes"], min(mem["floorMaximumMegabytes"], total * mem["floorBasisPoints"] // 10000))
    window = total - floor - unmanaged
    holders, runs, queued, started = [list(row) for row in FIX["holders"]], [], 0, 0
    for second in range(0, FIX["untilSeconds"] + 1, tick):
        holders = [row for row in holders if row[1] > second]
        runs = [end for end in runs if end > second]
        if second and second % stream["everySeconds"] == 0:
            queued += 1
        free = window - sum(row[0] for row in holders) - len(runs) * stream["megabytes"]
        if head <= free:
            return {"headStartsSeconds": second, "startedAhead": started}
        far = free * 10000 < head * wait["farHeadBasisPoints"]
        waited, admitted = second * 1000, 0
        while queued and stream["megabytes"] <= free:
            beside = stream["megabytes"] <= window - head - (len(runs)) * stream["megabytes"]
            passes = waited < wait["bypassMilliseconds"] or waited >= wait["deadlineBatchMilliseconds"] and (beside or far and waited < wait["starvedMilliseconds"] and len(runs) < wait["maximumBypasses"])
            if not passes:
                break
            runs.append(second + stream["runSeconds"])
            free -= stream["megabytes"]
            queued -= 1
            admitted += 1
        started += admitted
    return {"headStartsSeconds": None, "startedAhead": started}


if __name__ == "__main__":
    print(json.dumps(run()))
