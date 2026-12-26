"""📄️ Writes the complete error blocks of carried checks, sorted by artifact: python3 fleet-blocks.py <output> <heading> <cargo.log …>"""
import collections, re, sys

output, heading, logs = sys.argv[1], sys.argv[2], sys.argv[3:]
groups = collections.OrderedDict()
for log in logs:
    lines, at = [line for line in open(log, encoding="utf8", errors="replace").read().splitlines() if not line.startswith("{")], 0
    while at < len(lines):
        if not re.match(r"error(\[E\d+\])?: (?!could not compile)", lines[at]):
            at += 1
            continue
        block = [lines[at]]
        at += 1
        while at < len(lines) and lines[at].strip() and not re.match(r"(error|warning)(\[|:)|\s+(Compiling|Checking) |\[\d+ ", lines[at]):
            block.append(lines[at])
            at += 1
        text = re.sub(r"/Users/[^ ]*?/\.cache/f/w/0/t/", "", "\n".join(block))
        found = re.search(r"🔌️plugins/([^/]+)/🗿️artifacts/([^/]+)", text)
        rows = groups.setdefault(" ".join(found.groups()) if found else "framework" if "🧰️framework" in text else "other", [])
        if text not in rows:
            rows.append(text)
with open(output, "w", encoding="utf8") as target:
    target.write(f"{heading}\nComplete logs: {', '.join(logs)}\n\n" + "".join(f"{name}: {len(rows)}\n" for name, rows in groups.items()))
    for name, rows in groups.items():
        target.write(f"\n\n######## {name} ({len(rows)})\n\n" + "\n\n".join(rows))
print(sum(map(len, groups.values())), "blocks in", len(groups), "groups")
