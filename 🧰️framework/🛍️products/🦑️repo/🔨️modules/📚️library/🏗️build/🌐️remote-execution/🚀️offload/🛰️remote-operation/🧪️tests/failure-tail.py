"""Independent oracle of `remoteFailureTailV1`: prints the expected tail of every vector of failure-tail.json with a single multi-line regular expression over the cleaned text instead of the line loop of the implementation."""
import json, re, sys

NOISE = re.compile(r"^(Run \S+ ended with exit code|\[(capacity|implementation)\]|Reading the project graph slice|\[repo\] still working)")
COMMAND = "process didn't exit successfully:"

def tail(text, limit):
    kept = []
    raw = text.split("\n")
    for i, line in enumerate(raw):
        if NOISE.match(line) or COMMAND in line:
            continue
        if re.fullmatch(r"Caused by:\s*", line) and i + 1 < len(raw) and COMMAND in raw[i + 1]:
            continue
        kept.append(line)
    cleaned = "\n".join(kept)
    blocks = [m.group(0) for m in re.finditer(r"^error(?:\[E\d+\])?:[^\n]*(?:\n(?!\s*\n|\s*$)[^\n]*)*", cleaned, re.M)]
    closing = [b for b in blocks if re.match(r"error: (could not compile|aborting due to)", b)]
    cause = [b for b in blocks if b not in closing]
    if not cause:
        return cleaned.strip()[-limit:]
    return "\n\n".join(cause + closing)[:limit]

rows = json.load(open(sys.argv[1], encoding="utf8"))
print(json.dumps([tail(r["text"], r["characters"]) for r in rows]))
