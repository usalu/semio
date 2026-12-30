import json, pathlib
cases = json.loads(pathlib.Path(__file__).with_name('find-unicode-boundary-vectors.json').read_text())['cases']
def piece(c, sensitive): return c if sensitive else c.lower()
def exact_whole_scalar_ranges(text, query, sensitive):
    needle = ''.join(piece(c, sensitive) for c in query)
    if not needle: return []
    found = []
    folded_offset = 0
    for start in range(len(text)):
        candidate = ''
        for end in range(start + 1, len(text) + 1):
            candidate += piece(text[end - 1], sensitive)
            if candidate == needle: found.append((folded_offset, start, end))
            if len(candidate) >= len(needle): break
        folded_offset += len(piece(text[start], sensitive))
    return found
for case in cases:
    found = exact_whole_scalar_ranges(case['text'],case['query'],case['matchCase'])
    assert [a for a,_,_ in found] == case['whole'], case['name']
    assert [[a,b] for _,a,b in found] == case['wholeRanges'], case['name']
    chosen = []; end = 0
    for _,a,b in found:
        if a >= end: chosen.append((a,b)); end = b
    parts = []; end = 0
    for a,b in chosen:
        parts.extend((case['text'][end:a],case['replacement'])); end = b
    result = ''.join(parts) + case['text'][end:] if chosen else None
    assert result == case['safe'], (case['name'],result)
assert 'Straße'.casefold().find('ss') != -1
print(f"{len(cases)} complete source-scalar Python oracle cases passed")
