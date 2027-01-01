"""📋️ Lists, crate by crate in the order Cargo began them, what a carried job said about each unit: `miss` with the reason, or `-` when the cache said nothing (restored, or compiled without a similar older unit; the output does not tell these two apart). Usage: python3 -I unit-list.py <job output> <output.tsv>"""
import re, sys

names, said = [], {}
part = "component"
for line in open(sys.argv[1], errors="replace"):
    if begun := re.match(r"\s+Compiling (\S+) v(\S+)", line):
        names.append((part, begun[1].replace("-", "_"), begun[2]))
    elif miss := re.match(r"\[units\] miss (\S+) (.*?) / ", line):
        said.setdefault((part, miss[1]), miss[2])
    elif "Finished `release`" in line:
        part = "describing tool"
with open(sys.argv[2], "w", encoding="utf8") as file:
    file.write("order\tpart\tcrate\tversion\tcache said\treason\n")
    for order, (part, name, version) in enumerate(names, 1):
        reason = said.get((part, name))
        file.write(f"{order}\t{part}\t{name}\t{version}\t{'miss' if reason else '-'}\t{reason or ''}\n")
print(len(names), "crates,", len(said), "missed")
