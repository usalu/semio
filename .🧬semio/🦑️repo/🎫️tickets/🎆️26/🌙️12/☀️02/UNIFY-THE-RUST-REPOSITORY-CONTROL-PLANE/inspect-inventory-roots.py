"""🌲 Attribute large public folder projections to their actual checkout roots."""
from collections import Counter
from pathlib import Path
import json
import re
import subprocess
ticket = Path(__file__).parent
g = ticket / "🗑️generated"
binary = g / "cs/inventory-6e3d0c8e1625/repo"
prefix = Counter()
examples = {}
pattern = re.compile(rb'"path":"((?:[^"\\]|\\.)*)"')
with subprocess.Popen([binary, "--lang=en", "--json", "tree", "monorepo", "--only-folder"], stdout=subprocess.PIPE) as child:
    tail = b""
    while block := child.stdout.read(128 * 1024):
        data = tail + block
        end = data.rfind(b"}")
        if end < 0:
            tail = data
            continue
        for match in pattern.finditer(data, 0, end):
            path = json.loads(b'"' + match[1] + b'"')
            head = "/".join(path.split("/")[:2])
            prefix[head] += 1
            examples.setdefault(head, path)
        tail = data[end+1:]
    assert child.wait() == 0
rows = [(head,count,examples[head]) for head,count in prefix.most_common(20)]
(g / "routes/inventory-root-distribution.json").write_text(json.dumps(rows, ensure_ascii=False, indent=2))
print(rows[:6])
