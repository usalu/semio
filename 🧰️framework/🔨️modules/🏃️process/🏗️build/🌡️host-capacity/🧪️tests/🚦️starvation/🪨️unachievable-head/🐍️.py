"""Independent oracle (derived from the contract, not the code): interactive requests pass a young batch head, so an interactive stream is never held by it; a batch stream is held behind an unachievable head from `headOfLineSeconds` (the head heads the line) and after `bypassSeconds` it reserves (nothing starts beside a running grant) until the head ages at `agingSeconds`, then the head releases everything because the host can never give it its memory. Original summary: a head that needs more than the host can ever give (room above the floor beside memory the ledger does not own) holds no barrier, so the stream is admitted as soon as it fits; an achievable head heads the line once aged: nothing is admitted ahead of it that does not fit beside it, and it is admitted the first second the room fits it."""
import json
import sys

f = json.load(open(sys.argv[1]))
need, size, every, run = f["head"]["megabytes"], f["stream"]["megabytes"], f["stream"]["arrivalEverySeconds"], f["stream"]["runSeconds"]


def play(foreign, priority):
    room = f["totalMegabytes"] - foreign - f["floorMegabytes"]
    live, queue, admitted, head_at = [], 0, 0, None
    for second in range(0, f["horizonSeconds"], f["stepSeconds"]):
        live = [end for end in live if end > second]
        if second % every == 0:
            queue += 1
        free = room - size * len(live)
        aged = second >= f["agingSeconds"]
        if not live and second >= f["overrideSeconds"] and need <= f["totalMegabytes"] - foreign - f["floorMegabytes"] + f["floorMegabytes"] // 2:
            head_at = second
            break
        if aged and need <= room:
            if free >= need:
                head_at = second
                break
            if free < need + size:
                continue
        pre = need > room and not aged and priority == "batch"
        held = pre and second >= f["headOfLineSeconds"]
        reserved = pre and second >= f["bypassSeconds"]
        step = 0
        while queue and not held and not (reserved and (live or step)) and room - size * len(live) >= size:
            step += 1
            queue -= 1
            admitted += 1
            live.append(second + run)
    return {"headAtSecond": head_at, "streamAdmitted": admitted, "achievable": need <= room}


print(json.dumps({name: play(row["foreignMegabytes"], row["priority"]) for name, row in f["cases"].items()}))
