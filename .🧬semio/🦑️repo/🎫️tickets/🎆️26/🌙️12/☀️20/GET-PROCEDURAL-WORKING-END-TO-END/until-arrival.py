"""⏳️ Leaves out lines that name a file another machine has not published yet, and puts them back once it arrives.

Usage: python3 until-arrival.py <repository root> <missing file> <edited file>=<regular expression of the lines> …
A block is named by two expressions, <first line>=><last line>: from the first match up to the next match of the second.
"""
import os, re, sys, time

def held(lines, pattern):
    if "=>" not in pattern:
        return {number for number, line in enumerate(lines) if re.search(pattern, line)}
    first, last = pattern.split("=>", 1)
    start = next(number for number, line in enumerate(lines) if re.search(first, line))
    return set(range(start, next(number for number in range(start, len(lines)) if re.search(last, lines[number])) + 1))


started = os.getcwd()
os.chdir(sys.argv[1])
missing, edits, taken = sys.argv[2], [argument.rsplit("=", 1) if False else argument.split("=", 1) for argument in sys.argv[3:]], {}
if not os.path.exists(missing):
    for path, pattern in edits:
        lines = open(path, encoding="utf8").read().splitlines(keepends=True)
        out = held(lines, pattern)
        kept = os.path.join(os.path.dirname(os.path.abspath(sys.argv[0]) if os.path.isabs(sys.argv[0]) else os.path.join(started, sys.argv[0])), "🗑️generated", "held", time.strftime("%Y%m%d-%H%M%S"), path)
        os.makedirs(os.path.dirname(kept), exist_ok=True)
        open(kept, "w", encoding="utf8").write("".join(lines))
        print(time.strftime("%T"), "the author's version is kept in", kept, flush=True)
        gone = [(number, lines[number]) for number in sorted(out)]
        with open(path, "w", encoding="utf8") as output:
            output.write("".join(line for number, line in enumerate(lines) if number not in out))
        taken[path] = (gone, "".join(lines), open(path, encoding="utf8").read())
        print(time.strftime("%T"), len(gone), "lines left out of", path, flush=True)
while taken and not os.path.exists(missing):
    time.sleep(5)
for path, (gone, original, edited) in taken.items():
    now = open(path, encoding="utf8").read()
    if now == edited:
        open(path, "w", encoding="utf8").write(original)
        print(time.strftime("%T"), "original back in", path, flush=True)
    else:
        print(time.strftime("%T"), "changed meanwhile, put back by hand unless the lines are there:", path, [line.strip() for _, line in gone if line not in now], flush=True)
