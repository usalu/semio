import hashlib, json, sys

with open(sys.argv[1], encoding='utf-8') as file:
    law = json.load(file)
assert hashlib.sha256(law['path'].encode('utf-8')).hexdigest() == law['digest']
assert str(int.from_bytes(bytes([law['revisionByte']]) * 8, 'big')) == law['publicationRevision']
for row in law['cases']:
    expected = row['path'] == law['path'] and row['selection'] == law['zone'] and row['revision'] == law['publicationRevision']
    assert expected == row['accepted'], row['name']
print(f"{len(law['cases'])} issuer cases and SHA-256 matched")
