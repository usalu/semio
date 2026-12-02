#!/usr/bin/env python3
"""🔍️ Resolves the sampled native allocation stacks from the publication probe."""

from collections import Counter
from pathlib import Path
import re
import subprocess


output = Path(__file__).resolve().parent / "🗑️generated"
executable = output / "codex-plugin-original-emission-test-profile"
events = re.findall(r"HEAP (\d+) (\d+) ([0-9a-f ]+)",
                    (output / "codex-original-emission-profile.log").read_text())
addresses = sorted({address for _, _, frames in events for address in frames.split()})
source = subprocess.run(["addr2line", "-f", "-e", str(executable)],
                        input="\n".join(f"0x{address}" for address in addresses),
                        text=True, capture_output=True, check=True).stdout.splitlines()
locations = dict(zip(addresses, zip(source[::2], source[1::2], strict=True), strict=True))
totals = Counter()
crate_totals = Counter()
allocator = {
    "semio_framework_trace", "semio_framework_trace_memory_testing",
    "semio_framework_value_testing_allocator",
}
with (output / "original-emission-allocation-stacks.txt").open("w") as report:
    for allocation, release, frames in events:
        stack = [locations[address] for address in frames.split()]
        relevant = []
        crates = []
        for symbol, position in stack:
            owner = re.search(r"semio_[a-z0-9_]+?(?=\d+H)", symbol)
            if owner and owner[0] not in allocator:
                crates.append(owner[0])
                relevant.append(f"{owner[0]} {symbol} {position}")
        selected = tuple(dict.fromkeys(relevant))
        totals[selected[:2]] += int(allocation)
        if crates:
            crate_totals[crates[0]] += int(allocation)
        if int(allocation) > 0:
            print(f"{allocation} {release} {' ; '.join(selected)}", file=report)
    print("\nTotals by allocator call site")
    for frames, amount in totals.most_common(45):
        if amount:
            print(f"{amount:6}  {' ; '.join(frames)}")
print("Totals by crate", crate_totals.most_common())
print("Events and requested bytes", len(events), sum(int(requested) for requested, _, _ in events))
