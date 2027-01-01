"""⏱️ Says of carried jobs when Cargo reached one crate (by the elapsed time the job prints beside its output), how many crates it had begun and how many had missed the cache until then, and which began first. Usage: python3 -I until-crate.py <crate> <job output>…"""
import re, sys

for path in sys.argv[2:]:
    begun, missed, clock, found = 0, [], None, None
    for line in open(path, errors="replace"):
        if time := re.match(r"\[(?:(\d+) h )?(?:(\d+) min )?(\d+) s\]", line):
            clock = int(time[1] or 0) * 3600 + int(time[2] or 0) * 60 + int(time[3])
        elif crate := re.match(r"\s+Compiling (\S+) v", line):
            begun += 1
            if crate[1] == sys.argv[1] and found is None:
                found = (clock, begun, len(missed))
        elif miss := re.match(r"\[units\] miss (\S+) ", line):
            missed.append(miss[1])
    print(path.split("queue-")[-1], "| reached after", found and f"{found[0]} s, {found[1]} crates begun, {found[2]} missed", "| in all", begun, "begun,", len(missed), "missed, first", missed[:2])
