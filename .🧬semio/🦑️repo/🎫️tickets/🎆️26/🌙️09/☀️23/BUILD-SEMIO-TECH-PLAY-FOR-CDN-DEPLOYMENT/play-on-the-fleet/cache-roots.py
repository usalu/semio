"""🌱️ Finds where a chain of cache misses begins: of the units a carried job reports as missed, those that differ in something that is not itself a missed unit of the same job. Usage: python3 -I cache-roots.py <job output>… [--tool: the part after the component, where the describing tool is built]"""
import collections, re, sys

PART = 1 if "--tool" in sys.argv else 0
for path in [word for word in sys.argv[1:] if word != "--tool"]:
    parts = open(path, errors="replace").read().split("Finished `release`")
    text = parts[min(PART, len(parts) - 1)]
    missed = {}
    for name, rest in re.findall(r"^\[units\] miss (\S+) (.*?) / ", text, re.M):
        missed.setdefault(name, rest)
    roots, kinds = [], collections.Counter()
    for name, rest in missed.items():
        parts = [part for part in rest.partition("differs in ")[2].split(",") if part]
        kinds.update({part.split(":")[0] for part in parts} or {rest[:40]})
        fresh = [part for part in parts if not (part.startswith("extern:") and part[7:] in missed)]
        if fresh or not parts:
            roots.append((name, rest if not parts else ",".join(fresh)))
    print(path.split("queue-")[-1], "| missed", len(missed), "|", dict(kinds.most_common(8)))
    for name, why in roots[:40]:
        print("  ", name, "<-", why[:260])
