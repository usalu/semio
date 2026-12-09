"""🎲️ Generates the seeded chaos traces of the replica engine (`🧫️fixtures/🌪️traces.json`) without a library: a xorshift32 stream drives rounds in which every machine edits its own paths, publishes, and then every machine follows, so each round ends with the same tree on all machines. The expected tree is tracked by the generator itself, independent of any engine.
@see ./🧫️fixtures/🌐️scenarios.json for the step vocabulary
@see ../🧬️schema/🔣️.json"""
import json
import os
import sys

HERE = os.path.dirname(os.path.abspath(__file__))
TARGET = os.path.join(HERE, "🧫️fixtures", "🌪️traces.json")
PATHS = ["a.txt", "b.txt", "d0/c.txt", "d0/e/f.txt", "d1/g.txt", "h", "d2/i/j.bin", "k.txt", "d1/l.txt", "m"]
SEEDS = [1, 2, 3, 4, 5, 6, 8, 9]
MACHINES = ["a", "b", "c"]
ROUNDS = 7


class Stream:
    def __init__(self, seed):
        self.state = (seed * 2654435761 + 1) & 0xFFFFFFFF or 1

    def next(self, bound):
        x = self.state
        x ^= (x << 13) & 0xFFFFFFFF
        x ^= x >> 17
        x ^= (x << 5) & 0xFFFFFFFF
        self.state = x
        return x % bound


def trace(seed):
    stream, tree, steps, clock = Stream(seed), {}, [], [1700000000]
    for round_number in range(ROUNDS):
        taken = set()
        for machine in MACHINES:
            for _ in range(1 + stream.next(3)):
                path = PATHS[stream.next(len(PATHS))]
                if path in taken or any(other != path and (other.startswith(path + "/") or path.startswith(other + "/")) for other in taken):
                    continue
                taken.add(path)
                clock[0] += 1
                current = tree.get(path)
                choice = stream.next(4)
                if current is None or choice == 0:
                    if current is not None:
                        steps.append({"do": "delete", "who": machine, "path": path})
                    sticky = current is not None and current[0] == "f" and current[2]
                    if stream.next(4) == 0:
                        steps.append({"do": "link", "who": machine, "path": path, "text": "target-%d" % stream.next(9)})
                        tree[path] = ("l", steps[-1]["text"])
                    else:
                        text = "%s r%d t%d\n" % (path, round_number, clock[0])
                        executable = stream.next(5) == 0
                        steps.append({"do": "write", "who": machine, "path": path, "text": text, "mtime": clock[0], "executable": executable})
                        tree[path] = ("f", text, executable or sticky)
                elif choice == 1:
                    steps.append({"do": "delete", "who": machine, "path": path})
                    del tree[path]
                else:
                    if current[0] == "l":
                        steps.append({"do": "delete", "who": machine, "path": path})
                    text = "%s r%d t%d\n" % (path, round_number, clock[0])
                    executable = stream.next(5) == 0
                    steps.append({"do": "write", "who": machine, "path": path, "text": text, "mtime": clock[0], "executable": executable})
                    tree[path] = ("f", text, executable or (current[0] == "f" and current[2]))
            steps.append({"do": "publish", "who": machine, "expect": {}})
        for machine in MACHINES:
            steps.append({"do": "follow", "who": machine})
        expected = {path: ("->" + row[1] if row[0] == "l" else row[1]) for path, row in tree.items()}
        bits = {path: row[2] for path, row in tree.items() if row[0] == "f"}
        for machine in MACHINES:
            steps.append({"do": "expect", "who": machine, "tree": expected, "executable": bits})
    return {"name": "seeded chaos trace %d: %d machines edit disjoint paths over %d rounds and every round ends on one tree" % (seed, len(MACHINES), ROUNDS), "steps": steps}


def main():
    document = json.dumps({"version": 1, "scenarios": [trace(seed) for seed in SEEDS]}, indent=1, ensure_ascii=False) + "\n"
    if "--check" in sys.argv:
        with open(TARGET, encoding="utf8") as handle:
            assert handle.read() == document, "traces.json is stale: run 🎲️traces.py"
        return
    with open(TARGET, "w", encoding="utf8") as handle:
        handle.write(document)


if __name__ == "__main__":
    main()
