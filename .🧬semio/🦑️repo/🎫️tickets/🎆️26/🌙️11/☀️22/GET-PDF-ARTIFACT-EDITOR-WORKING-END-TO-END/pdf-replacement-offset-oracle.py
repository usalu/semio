"""🔎️ Independent literal-match oracle for PDF find-and-replace vectors."""
import json
import re
import sys
from pathlib import Path


def replace(case):
    def folded(value):
        return value if case["matchCase"] else "".join(map(str.lower, value))

    slots = [at for at, character in enumerate(case["text"]) for _ in folded(character)]
    query = folded(case["query"])
    text = folded(case["text"])
    if not query:
        return None
    literal = re.compile(re.escape(query))
    start = case["only"]
    matches = literal.finditer(text) if start is None else [literal.match(text, start)] if start <= len(text) else []
    output = []
    end = 0
    for hit in matches:
        if hit is None or slots[hit.start()] < end:
            continue
        output.extend((case["text"][end:slots[hit.start()]], case["replacement"]))
        end = slots[hit.end() - 1] + 1
    return "".join(output) + case["text"][end:] if output else None


cases = json.loads(Path(sys.argv[1]).read_text(encoding="utf-8"))["replacements"]
for case in cases:
    assert replace(case) == case["result"], case
print(f"Independent Python re oracle passed {len(cases)} replacement vectors")
