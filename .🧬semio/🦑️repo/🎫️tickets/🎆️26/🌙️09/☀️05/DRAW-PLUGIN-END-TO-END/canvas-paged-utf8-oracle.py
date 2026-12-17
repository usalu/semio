"""🧪️ Generates the neutral UTF-8 page law using Python's independent UTF-8 decoder."""
import json
from pathlib import Path
import sys

width = 131072
cases = [(width, "ä"), (width-1, "🔑ä"), (width-2, "界é"), (2*width-3, "🌑é"), (3*width, "内容")]
out = []
for prefix, tail in cases:
    raw = ("a"*prefix + tail).encode()
    cuts = [0]
    for limit in range(width, len(raw), width):
        for end in range(limit, limit-4, -1):
            try:
                raw[cuts[-1]:end].decode("utf-8", "strict")
            except UnicodeDecodeError:
                continue
            cuts.append(end)
            break
        else:
            raise AssertionError(limit)
    cuts.append(len(raw))
    out.append({"prefix": prefix, "tail": tail, "cuts": cuts})
path = Path(sys.argv[1])
with path.open("x", encoding="utf-8") as file:
    json.dump({"pageBytes": width, "cases": out}, file, ensure_ascii=False, indent=2)
    file.write("\n")
