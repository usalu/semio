"""🧮️ Independent model of the memory border of a second slice read: the least available megabytes beside one running read that let a second start, from the gate's policy itself. Reads {memory,totals,read} on stdin."""
import json, sys

data = json.load(sys.stdin)
memory, read = data["memory"], data["read"]


def border(total):
    floor = min(total, max(memory["floorMinimumMegabytes"], min(memory["floorMaximumMegabytes"], total * memory["floorBasisPoints"] // 10000)))
    return floor + 2 * read - read


print(json.dumps([border(total) for total in data["totals"]]))

