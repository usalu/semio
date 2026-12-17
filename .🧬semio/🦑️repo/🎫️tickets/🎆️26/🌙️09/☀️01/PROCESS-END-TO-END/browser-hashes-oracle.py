import hashlib, sys
h = hashlib.sha256()
with open(sys.argv[1], 'rb') as f:
    for chunk in iter(lambda: f.read(1048576), b''):
        h.update(chunk)
assert h.hexdigest() == sys.argv[2]
print('Python staged component hash oracle passed')
