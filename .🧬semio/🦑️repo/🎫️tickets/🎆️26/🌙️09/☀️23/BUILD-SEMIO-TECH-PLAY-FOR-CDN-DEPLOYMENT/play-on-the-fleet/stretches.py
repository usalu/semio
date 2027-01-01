"""📐 Cuts each green build of a play component into stretches by the clock in its output: until semio-plugin (restoring), the component's own crates, the last two crates, and the describing tool. Usage: python3 -I stretches.py <job output>…"""
import re, sys

total = [0, 0, 0, 0]
count = 0
for path in sys.argv[1:]:
    clock, marks, finished = 0, {}, []
    for line in open(path, errors="replace"):
        if found := re.match(r"\[(?:(\d+) h )?(?:(\d+) min )?(\d+) s\]", line):
            clock = int(found[1] or 0) * 3600 + int(found[2] or 0) * 60 + int(found[3])
        elif found := re.match(r"\s+Compiling (\S+) v", line):
            marks.setdefault(found[1], clock)
        elif "Finished `release`" in line:
            finished.append(clock)
    last = [name for name in marks if re.match(r"semio-hub-.*-component$", name)]
    library = last and last[0][: -len("-component")]
    if not finished or not last or library not in marks:
        continue
    cut = [marks["semio-plugin"], marks[library], finished[0], finished[1] if len(finished) > 1 else finished[0]]
    row = [round((b - a) / 60, 1) for a, b in zip([0, *cut], cut)]
    total = [a + b for a, b in zip(total, row)]
    count += 1
    print(path.split("queue-")[-1][:-4], "| to semio-plugin", row[0], "| own crates", row[1], "| last two", row[2], "| tool", row[3])
print(count, "builds:", [round(value) for value in total], "minutes")
