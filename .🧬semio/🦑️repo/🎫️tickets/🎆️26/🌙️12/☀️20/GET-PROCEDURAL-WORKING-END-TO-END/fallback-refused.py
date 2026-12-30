"""🔎️ For every unmeasurable-command refusal of a traced log: the action commands sent in the 400 ms before it: `fallback-refused.py <log>... [--full]`."""
import re, sys

full = "--full" in sys.argv
for path in [a for a in sys.argv[1:] if a != "--full"]:
    lines = open(path).read().split("\n")
    seen = 0
    for index, line in enumerate(lines):
        if "trace out" not in line or "command-unmeasurable" not in line:
            continue
        at = float(line.split()[0])
        sent = []
        for earlier in lines[max(0, index - 1500):index]:
            if "trace in" in earlier and re.search(r"cursor:\{[^}]*kind:1,", earlier):
                t = float(earlier.split()[0])
                body = re.search(r"bytes:<(\d+)B ([^>]*)>", earlier)[2]
                if at - t < 0.4:
                    verb = re.search(r"#(?:editor|viewer)\.([A-Za-z]+)", body)
                    window = re.search(r"^\.[^.]{0,3}\.?(?:@[0-9a-f]+\.)?(?:edit\.)?([A-Za-z]+)\.", body)
                    sent.append((round(t, 3), verb[1] if verb else "?", "deadline" if "drawDeadline" in body else "", body))
        print(path.split("/")[-1], at, [(t, v, d) for t, v, d, _ in sent])
        if full and sent:
            print(sent[-1][3])
        seen += 1
        if seen == 3:
            break
