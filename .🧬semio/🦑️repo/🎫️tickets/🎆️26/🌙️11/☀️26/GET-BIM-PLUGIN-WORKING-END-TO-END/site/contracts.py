"""🤝️ Refuses an interface that a component cannot talk to: every strict decoder of the framework accepts the same field names in the interface's sources as in the component's build snapshot. usage: python3 -I contracts.py <interface src> <component snapshot>; exit 1 names file, function and fields."""
import os, re, sys

interface, snapshot = sys.argv[1:]
SKIP = {"node_modules", ".cache", "target", "🧪️tests", "🧫️fixtures", "📖️stories", "dist"}
CALL = re.compile(r"\b(?:record|exact|exactKeys|exactFields|fields|strict)\w*\(\s*[\w.\[\]]+\s*,\s*\[([^\]\[]{0,1200})\]")
OWNER = re.compile(r"(?m)^[ \t]*(?:export\s+)?(?:async\s+)?(?:function\s*\*?\s*(\w+)|const\s+(\w+)\s*=|\*(\w+)\()")


def decoders(root):
    found = {}
    for folder, names, files in os.walk(os.path.join(root, "🧰️framework")):
        names[:] = [name for name in names if name not in SKIP]
        for name in files:
            if not name.endswith((".ts", ".tsx")) or ".test." in name:
                continue
            path = os.path.join(folder, name)
            with open(path, encoding="utf-8", errors="replace") as handle:
                text = handle.read()
            owners = [(match.start(), next(group for group in match.groups() if group)) for match in OWNER.finditer(text)]
            for call in CALL.finditer(text):
                keys = frozenset(re.findall(r"[\"']([\w$-]+)[\"']", call[1]))
                if keys:
                    owner = next((label for start, label in reversed(owners) if start <= call.start()), "")
                    found.setdefault((os.path.relpath(path, root), owner), set()).add(keys)
    return found


ours, theirs = decoders(interface), decoders(snapshot)
failed = 0
for key in sorted(ours.keys() & theirs.keys()):
    if ours[key] == theirs[key]:
        continue
    failed += 1
    a, b = set().union(*ours[key]), set().union(*theirs[key])
    print(f"{key[0]} {key[1]}: only interface {sorted(a - b)}, only component {sorted(b - a)}" + ("" if a != b else " (same names, different shapes)"))
print(f"[contracts] {len(ours.keys() & theirs.keys())} decoders compared, {failed} differ")
sys.exit(1 if failed else 0)
