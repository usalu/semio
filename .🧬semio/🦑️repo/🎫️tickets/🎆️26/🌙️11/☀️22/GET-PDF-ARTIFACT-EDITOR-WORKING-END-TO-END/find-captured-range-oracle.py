import json
import pathlib

cases = json.loads(pathlib.Path(__file__).with_name("find-captured-range-vectors.json").read_text())
for case in cases:
    def fold(character):
        return character if case["caseSensitive"] else character.lower()
    text = case["text"]
    folded = "".join(map(fold, text))
    needle = "".join(map(fold, case["query"]))
    boundaries = {0: 0}
    offset = 0
    byte = 0
    for character in text:
        offset += len(fold(character))
        byte += len(character.encode())
        boundaries[offset] = byte
    start = case["offset"]
    end = start + len(needle)
    result = [boundaries[start], boundaries[end]] if start in boundaries and end in boundaries and folded[start:end] == needle else None
    assert result == case["expected"], (case, result)
    print(case["offset"], result)
