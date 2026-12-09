"""🐍️ Independent model of the parking of freed ids while passes overlap: answers the highest row id, digest id and the ids still parked of a scripted churn, to compare with `RemoteCacheIndexV1`."""
import json
import sys


class Park:
    def __init__(self):
        self.serial = 0
        self.open = []
        self.queue = []

    def begin(self):
        self.serial += 1
        self.open.append(self.serial)
        return self.serial

    def end(self, token, give):
        self.open.remove(token)
        oldest = min(self.open) if self.open else float("inf")
        while self.queue and self.queue[0][1] < oldest:
            give(self.queue.pop(0)[0])

    def park(self, ident):
        self.serial += 1
        self.queue.append((ident, self.serial))


class Ids:
    def __init__(self):
        self.free = []
        self.top = 0
        self.park_ = Park()

    def allocate(self):
        if self.free:
            return self.free.pop()
        self.top += 1
        return self.top - 1

    def release(self, ident):
        if self.park_.open:
            self.park_.park(ident)
        else:
            self.free.append(ident)

    def begin(self):
        return self.park_.begin()

    def end(self, token):
        self.park_.end(token, self.free.append)


def run(scenario):
    rows, digests = Ids(), Ids()
    held = []
    serial = 0
    previous = (rows.begin(), digests.begin())
    for _ in range(scenario["rounds"]):
        current = (rows.begin(), digests.begin())
        for _ in range(scenario["perRound"]):
            row = rows.allocate()
            ref = digests.allocate()
            slot = digests.allocate()
            held.append((row, ref, slot))
            serial += 1
            if len(held) > scenario["live"]:
                old_row, old_ref, old_slot = held.pop(0)
                digests.release(old_ref)
                digests.release(old_slot)
                rows.release(old_row)
        rows.end(previous[0])
        digests.end(previous[1])
        previous = current
    rows.end(previous[0])
    digests.end(previous[1])
    return {"name": scenario["name"], "rowExtent": rows.top, "digestExtent": digests.top, "rowsParked": len(rows.park_.queue), "digestsParked": len(digests.park_.queue)}


if __name__ == "__main__":
    print(json.dumps([run(scenario) for scenario in json.load(sys.stdin)["scenarios"]]))
