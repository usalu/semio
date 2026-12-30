"""🧪 Use Python substring positions and original scalar endpoints as an independent oracle."""
from hashlib import sha256
from itertools import product
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("pdf-find-stream-cases.json").read_text())

def words(limit):
    return ["".join(units) for length in range(limit + 1) for units in product(fixture["alphabet"], repeat=length)]

def pieces(text, exact):
    return list(text) if exact else [scalar.lower() for scalar in text]

def folded_text(text, exact):
    units = pieces(text, exact)
    ends = {0}
    size = 0
    for token in units:
        size += len(token)
        ends.add(size)
    return "".join(units), ends

def expected_positions(haystack, boundaries, needle):
    if not needle:
        return []
    positions = []
    start = haystack.find(needle)
    while start != -1:
        if start in boundaries and start + len(needle) in boundaries:
            positions.append(start)
        start = haystack.find(needle, start + 1)
    return positions

cases = 0
digest = sha256()
for exact in (False, True):
    texts = [folded_text(text, exact) for text in words(fixture["textLength"])]
    for query in words(fixture["queryLength"]):
        needle = "".join(pieces(query, exact))
        for haystack, boundaries in texts:
            positions = expected_positions(haystack, boundaries, needle)
            digest.update((json.dumps(positions, separators=(",", ":")) + "\n").encode())
            cases += 1

stress = fixture["stress"]
assert ("a" * (stress["needleLength"] - 1) + "b") not in "a" * stress["textLength"]
actual = digest.hexdigest()
if "expected" in fixture:
    assert actual == fixture["expected"], actual
print(f"{cases} source-range cases: {actual}")
