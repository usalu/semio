"""🗿️ Independent Python oracle (standard library only) of persistent holders in host admission. Contract modelled, not the implementation: memory held by a grant of a persistent operation (a resident service) never releases, so it is not reachable for a head of the line. A head that needs more than the reachable memory (the host above the floor beside what the gate does not own, minus the persistent holders) holds no line: every later request that fits the room runs. A reachable head that aged and is far yields only the far-head share to the stream: the reachable memory minus the head minus every grant admitted since the head arrived; a far head that also waited the batch deadline is bypassed by what fits the room now, whether or not it fits beside it, until `MAXIMUM_BYPASSES` have run ahead of it (grants admitted since it arrived count). A head that fits now runs and the stream takes what is left."""
import json
import os

HERE = os.path.dirname(os.path.abspath(__file__))
FIX = json.load(open(os.path.join(HERE, "🧫️fixtures", "🔣️.json"), encoding="utf-8"))


BATCH_DEADLINE_SECONDS, MAXIMUM_BYPASSES, GRANT_AGE_SECONDS = 300, 6, 900


def run(case, persistent):
    held = sum(grant["megabytes"] for grant in FIX["grants"])
    room = FIX["totalMegabytes"] - FIX["unmanagedMegabytes"] - held - FIX["floorMegabytes"]
    share = FIX["totalMegabytes"] - FIX["floorMegabytes"] - FIX["unmanagedMegabytes"]
    kept = sum(grant["megabytes"] for grant in FIX["grants"] if persistent and grant["operation"] == "interactive-service")
    reach = share - kept
    head = case.get("headMegabytes", FIX["headMegabytes"])
    head_runs = head <= room
    free = room - head if head_runs else room
    ahead, taken = [], held
    passed = len(FIX["grants"]) if case["headWaitedSeconds"] >= GRANT_AGE_SECONDS else 0
    for index, need in enumerate(case.get("stream", FIX["stream"])):
        if need > free:
            continue
        far = room * 10000 < head * FIX["farBasisPoints"]
        bypass = far and case["headWaitedSeconds"] >= BATCH_DEADLINE_SECONDS and passed + len(ahead) < MAXIMUM_BYPASSES
        if head_runs or head > reach or far and need <= reach - head - taken or bypass:
            ahead.append(index)
            free -= need
            taken += need
    return {"ahead": ahead, "head": head_runs}


if __name__ == "__main__":
    print(json.dumps([{"persistent": run(case, True), "classic": run(case, False)} for case in FIX["cases"]]))
