"""🧮️ Per traced run: stalled or settled, evaluate requests after the drag, rejected publications and failed ticks after the last one: `fallback-stallcheck.py <log>...`."""
import re, sys

for path in sys.argv[1:]:
    after, lines, state = False, [], "?"
    for line in open(path):
        after = after or "MARK-DRAG" in line
        if after:
            lines.append(line)
        if re.match(r'[\d.]+ eval "(Computing|settled)', line):
            state = line.split('"')[1]
    invokes = [float(l.split()[0]) for l in lines if "[trace out]" in l and 'capability:"evaluate"' in l]
    faults = [(float(l.split()[0]), "tick" if "scheduled dispatch" in l else "background") for l in lines if ("stale immutable document root" in l or "capacity was measured" in l) and re.match(r"[\d.]+ (error|debug) ", l) and ("scheduled dispatch" in l or "overtaken" in l)]
    last = invokes[-1] if invokes else None
    print(path.split("/")[-1], state, f"evaluate={len(invokes)} last-evaluate={last} faults={faults[:8]}")
