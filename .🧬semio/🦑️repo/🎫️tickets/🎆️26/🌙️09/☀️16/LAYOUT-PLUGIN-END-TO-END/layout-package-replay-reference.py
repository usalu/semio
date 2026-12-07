import hashlib
import json
import sys
import zlib

with open(sys.argv[1], encoding="utf-8") as file:
    cases = json.load(file)
for case in cases:
    source = bytes(index % 251 for index in range(case["length"]))
    pages = [memoryview(source)[offset:offset + 256] for offset in range(0, len(source), 256)]
    assert all(0 < len(page) <= 256 for page in pages)
    assert b"".join(pages) == source
    digest = hashlib.sha256()
    crc = 0
    for page in pages:
        digest.update(page)
        crc = zlib.crc32(page, crc)
    assert digest.hexdigest() == case["sha256"]
    assert f"{crc:08x}" == case["crc32"]
print(f"{len(cases)} bounded replay fixtures matched hashlib and zlib")
