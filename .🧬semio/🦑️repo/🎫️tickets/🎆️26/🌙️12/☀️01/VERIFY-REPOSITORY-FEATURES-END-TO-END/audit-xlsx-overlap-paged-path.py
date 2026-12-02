"""🧪 Exercise neutral multiple-page AVL path and every-prefix cancellation."""
import json
from pathlib import Path

root = Path(__file__).resolve().parent
case = json.loads((root / "xlsx-overlap-path-chunk-cases.json").read_text())
class Pages:
    def __init__(self): self.pages = []
    def push(self, value):
        if not self.pages or len(self.pages[-1]) == 3: self.pages.append([])
        self.pages[-1].append(value)
    def front(self): return self.pages[0][0] if self.pages else None
    def pop(self):
        value = self.pages[-1].pop()
        if not self.pages[-1]: self.pages.pop()
        return value
for cut in range(len(case["steps"]) + 1):
    path = Pages()
    for value in case["steps"][:cut]:
        path.push(value)
        assert path.front() == case["steps"][0]
    assert [path.pop() for _ in range(cut)] == list(reversed(case["steps"][:cut]))
    assert path.front() is None and not path.pages
path = Pages()
for value in case["steps"]: path.push(value)
assert [path.pop() for _ in case["steps"]] == case["expectedPop"]
print("neutral multi-page fixture and every-prefix cancellation passed")
