"""🧠️ Independent model of the memory bounds and of the governor: soft = max(floor, host * soft%), hard = min(ceiling, max(host * hard%, soft)), soft = min(soft, hard), buffer = max(floor, host * buffer%), index = soft * index%; the governor judges every heap sample: above hard is level 2, above soft level 1, a level held until the heap is at most relax% of its bound; at level 1 and 2 it requests a background collection every `reclaimEverySamples` samples, at level 2 it sheds every `shedEverySamples` samples, entering a level acts at once; a request that did not lower the heap by gainPercent of the heap at the previous request doubles the waits (capped at maxReclaimEverySamples and maxShedEverySamples), a request that did resets them. Reads {"policy", "bounds", "governors"} from stdin and writes {"bounds", "governors"}.
Der unabhängige Rechner der Speichergrenzen und des Reglers."""
import json
import sys


def bounds(policy, host):
    wanted = max(policy["softFloorBytes"], host * policy["softPercentOfHost"] // 100)
    hard = min(policy["hardCeilingBytes"], max(host * policy["hardPercentOfHost"] // 100, wanted))
    soft = min(wanted, hard)
    return {"softBytes": soft, "hardBytes": hard, "bufferBytes": max(policy["bufferFloorBytes"], host * policy["bufferPercentOfHost"] // 100), "indexBytes": soft * policy["indexPercentOfSoft"] // 100}


def governor(policy, case):
    limit = bounds(policy, case["hostBytes"])
    relax = lambda value: value * policy["relaxPercent"] // 100
    wait = lambda base, cap, strikes: min(cap, base * 2 ** min(strikes, 30))
    level, since_reclaim, since_shed, strikes, requested, rows = 0, 0, 0, 0, None, []
    for heap in case["samples"]:
        above = 2 if heap > limit["hardBytes"] else 1 if heap > limit["softBytes"] else 0
        if level == 2 and heap > relax(limit["hardBytes"]):
            held = 2
        elif level >= 1 and heap > relax(limit["softBytes"]):
            held = 1
        else:
            held = 0
        nxt = max(above, held)
        if nxt == 0:
            since_reclaim, since_shed, strikes, requested = 0, 0, 0, None
        elif nxt > level:
            strikes, requested = 0, None
            since_reclaim = policy["maxReclaimEverySamples"]
            if nxt == 2:
                since_shed = policy["maxShedEverySamples"]
        else:
            since_reclaim += 1
            if nxt == 2:
                since_shed += 1
        reclaim, shed = None, False
        if nxt >= 1 and since_reclaim >= wait(policy["reclaimEverySamples"], policy["maxReclaimEverySamples"], strikes):
            if requested is not None:
                strikes = strikes + 1 if heap * 100 > requested * (100 - policy["gainPercent"]) else 0
            since_reclaim, requested, reclaim = 0, heap, "async"
        if nxt == 2 and since_shed >= wait(policy["shedEverySamples"], policy["maxShedEverySamples"], strikes):
            since_shed = 0
            shed = True
        level = nxt
        rows.append({"level": level, "reclaim": reclaim, "shed": shed})
    return rows


request = json.load(sys.stdin)
policy = request["policy"]
json.dump({"bounds": [bounds(policy, host["hostBytes"]) for host in request["bounds"]], "governors": [governor(policy, case) for case in request["governors"]]}, sys.stdout)
