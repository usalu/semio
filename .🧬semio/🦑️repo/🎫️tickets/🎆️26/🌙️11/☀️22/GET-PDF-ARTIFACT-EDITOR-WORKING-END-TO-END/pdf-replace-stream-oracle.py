"""🧪 Compare streaming replacement against Python substring locations and Unicode boundaries."""
from hashlib import sha256
from itertools import product
import json
from pathlib import Path

fixture = json.loads(Path(__file__).with_name("pdf-replace-stream-cases.json").read_text())

def words(limit):
    return ["".join(units) for length in range(limit + 1) for units in product(fixture["alphabet"], repeat=length)]

def fold(value, exact):
    return "".join(character if exact else character.lower() for character in value)

def prepare(text, exact):
    end = 0
    boundary = {0: 0}
    for index, character in enumerate(text, 1):
        end += len(fold(character, exact))
        boundary[end] = index
    return text, fold(text, exact), boundary

def replace(prepared, needle, replacement, only=None):
    text, folded, boundary = prepared
    if not needle:
        return None
    copied = 0
    chunks = []
    start = folded.find(needle) if only is None else only
    while start != -1 and start + len(needle) <= len(folded):
        end = start + len(needle)
        if start in boundary and end in boundary and folded.startswith(needle, start):
            chunks.extend([text[copied:boundary[start]], replacement])
            copied = boundary[end]
            start = end - 1
        if only is not None:
            break
        start = folded.find(needle, start + 1)
    return "".join([*chunks, text[copied:]]) if chunks else None

digest = sha256()
cases = 0
for exact in (False, True):
    texts = [prepare(text, exact) for text in words(fixture["textLength"])]
    for query in words(fixture["queryLength"]):
        needle = fold(query, exact)
        for text in texts:
            modes = (None, *range(len(text[1]) + 1))
            for only in modes:
                result = replace(text, needle, fixture["replacement"], only)
                digest.update((json.dumps(result, ensure_ascii=False, separators=(",", ":")) + "\n").encode())
                cases += 1
actual = digest.hexdigest()
if "expected" in fixture:
    assert actual == fixture["expected"], actual
print(f"{cases} source-range replacements: {actual}")
