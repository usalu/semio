"""🧪 Compare Unicode 16 records and portable match vectors with Python casefold."""
import hashlib
import json
from pathlib import Path
import struct
import sys
import unicodedata

root = Path(__file__).parent
source = (root / "unicode-word-16" / "CaseFolding.txt").read_bytes()
assert hashlib.sha256(source).hexdigest() == "6f1f9c588eb4a5c718d9e8f93b782685e5c7fec872cf05e8e6878053599e09bb"
raw = Path(sys.argv[1]).read_bytes()
assert hashlib.sha256(raw).hexdigest() == "f75ec0401c4765838cad1a25a1d0a43eedaee80f103f396b343b3637198218f2"
assert raw[:8] == b"SCF1\x10\0\0\0"
count = struct.unpack_from(">I", raw, 8)[0]
table = {cp: ''.join(chr(c) for c in seq if c) for cp, *seq in struct.iter_unpack(">4I", raw[12:])}
expected = {}
for line in source.decode().splitlines():
    body = line.split('#')[0].strip()
    if not body:
        continue
    scalar, status, mapping, *_ = [value.strip() for value in body.split(';')]
    if status in ('C', 'F'):
        expected[int(scalar, 16)] = ''.join(chr(int(c, 16)) for c in mapping.split())
assert count == len(table) == len(expected) == 1557 and table == expected

results = []
for case in json.loads((root / 'pdf-full-casefold-cases.json').read_text(encoding='utf-8')):
    text, query, sensitive = case['text'], case['query'], case['matchCase']
    for char in text + query:
        assert char.casefold() == table.get(ord(char), char), (unicodedata.unidata_version, char)
    fold = (lambda c: c) if sensitive else str.casefold
    needle = ''.join(map(fold, query))
    chars, starts, ends, folded = list(text), {}, {}, ''
    byte = 0
    for char in chars:
        starts[len(folded)] = byte
        folded += fold(char)
        byte += len(char.encode())
        ends[len(folded)] = byte
    hits = [] if not needle else [[start, starts[start], ends[start + len(needle)]] for start in starts if start + len(needle) in ends and folded[start:start + len(needle)] == needle]
    data = text.encode()
    replacement = case['replacement'].encode()
    all_result, copied = bytearray(), 0
    for _, start, end in hits:
        if start < copied:
            continue
        all_result.extend(data[copied:start])
        all_result.extend(replacement)
        copied = end
    all_result = (all_result + data[copied:]).decode() if copied else None
    one = [(data[:start] + replacement + data[end:]).decode() for _, start, end in hits]
    results.append({**case, 'hits': hits, 'one': one, 'all': all_result})
baseline = json.loads((root / 'find-run-slice-cases.json').read_text(encoding='utf-8'))
for case in baseline:
    if not case['matchCase']:
        for char in case['text'] + case['query']:
            assert char.casefold() == char.lower(), (case['name'], char)
print(json.dumps({'pythonUnicode': unicodedata.unidata_version, 'rows': count, 'cases': results, 'priorSliceCases': len(baseline)}, ensure_ascii=False))
