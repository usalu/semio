from pathlib import Path
import json
import struct

fixture = json.loads(Path(__file__).with_suffix('.json').read_text())
root = fixture['root']
replacement = fixture['replacement']
insertion = fixture['insertion']

class Overlay:
    def child_count(self):
        return len(root['children'])

    def child(self, index):
        if index == 0:
            return replacement
        if index == 1:
            return insertion
        if index == 2:
            return root['children'][1]
        raise IndexError(index)

def length(value):
    return struct.pack('<Q', value)

def field(value):
    data = value.encode('utf-8')
    yield from length(len(data))
    yield from data

def header(node, child_count=None):
    if 'name' not in node:
        yield from field(node['text'])
        return
    yield 0
    yield from field(node['name'])
    yield from length(len(node['attrs']))
    for name, value in node['attrs']:
        yield from field(name)
        yield from field(value)
    yield from length(len(node['children']) if child_count is None else child_count)

def subtree(node):
    yield from header(node)
    for child in node.get('children', []):
        yield from subtree(child)

def witness(overlay, target):
    if not 0 <= target < overlay.child_count():
        raise ValueError('target missing')
    yield from header(root, overlay.child_count())
    yield from length(target)
    for i in range(overlay.child_count()):
        yield from header(overlay.child(i))
    yield from subtree(overlay.child(target))

class Cursor:
    def __init__(self, source):
        self.source = iter(source)
        self.hash = 0xcbf29ce484222325
        self.done = False
        self.bytes = 0

    def advance(self, budget):
        used = 0
        while used < budget and not self.done:
            try:
                byte = next(self.source)
            except StopIteration:
                self.done = True
                break
            self.hash = ((self.hash ^ byte) * 0x100000001b3) & 0xffffffffffffffff
            self.bytes += 1
            used += 1
        return used

def encode_field(value):
    encoded = value.encode('utf-8')
    return len(encoded).to_bytes(8, 'little') + encoded

def encode_header(node):
    if 'name' not in node:
        return encode_field(node['text'])
    return (b'\0' + encode_field(node['name']) + len(node['attrs']).to_bytes(8, 'little')
            + b''.join(encode_field(k) + encode_field(v) for k, v in node['attrs'])
            + len(node['children']).to_bytes(8, 'little'))

def encode_tree(node):
    return encode_header(node) + b''.join(map(encode_tree, node.get('children', [])))

def reference_hash(data):
    value = 14695981039346656037
    for byte in data:
        value = (value ^ byte) * 1099511628211 % 18446744073709551616
    return f'{value:016x}'

materialized = dict(root, children=[replacement, insertion, root['children'][1]])
target = fixture['target']
reference = (encode_header(materialized) + target.to_bytes(8, 'little')
             + b''.join(map(encode_header, materialized['children']))
             + encode_tree(materialized['children'][target]))
expected = reference_hash(reference)
assert reference_hash(b'foobar') == '85944171f73967e8'
assert len(reference) == fixture['canonicalBytes']
assert expected == fixture['revision']
assert bytes(witness(Overlay(), target)) == reference
for budget in (1, 2, 7, 64, 4096):
    cursor = Cursor(witness(Overlay(), target))
    while not cursor.done:
        assert cursor.advance(budget) <= budget
    assert cursor.bytes == len(reference)
    assert f'{cursor.hash:016x}' == expected
assert Cursor(witness(Overlay(), target)).advance(0) == 0
try:
    bytes(witness(Overlay(), 3))
    raise AssertionError('missing target accepted')
except ValueError:
    pass
print(f'overlay revision {expected}; {len(reference)} canonical bytes; grants 1, 2, 7, 64, 4096 passed')
