#!/usr/bin/env python3
"""🧮 Groups the failing cases of a 5D retained run by law and cause. Usage: count-5d-cases.py <log>"""
import collections, re, sys
text = open(sys.argv[1], errors="ignore").read()
for law in re.finditer(r"thread '([a-z_0-9:]+)' \(\d+\) panicked at [^\n]*\n(\d+) of (\d+) cases failed:\n((?:[^\n]+\n)+)", text):
    groups = collections.defaultdict(list)
    for line in law[4].splitlines():
        case = re.match(r"([a-z0-9@-]+): (.*)", line)
        if case:
            message = re.search(r'message: "([^"]+)"', case[2])
            groups[(message[1] + " | " + re.sub(r"ValueError \{.*", "", case[2])[:170]) if message else case[2][:260]].append(case[1])
    print(f"== {law[1]}: {int(law[3]) - int(law[2])} of {law[3]} pass")
    for cause, cases in sorted(groups.items(), key=lambda item: -len(item[1]))[:14]:
        print(f"  {len(cases)}x {cause}: {' '.join(cases)[:330]}")
