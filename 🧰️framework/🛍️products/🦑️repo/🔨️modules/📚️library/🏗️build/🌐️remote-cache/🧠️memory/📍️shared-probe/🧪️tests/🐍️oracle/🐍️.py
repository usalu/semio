"""📍️ Independent Python oracle of the footprint of a Linux process: the proportional set size plus the swapped proportional set size of an `smaps_rollup` text, in bytes. Usage: python3 -I 🐍️.py <smaps text file>"""
import re, sys

text = open(sys.argv[1], encoding="utf-8").read()
fields = {name: int(value) for name, value in re.findall(r"^(Pss|SwapPss):\s+(\d+) kB$", text, re.M)}
print((fields["Pss"] + fields["SwapPss"]) * 1024)
