import itertools
import json
from pathlib import Path

root = Path(__file__).parents[7]
fixture = root / '✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🎮️commands/🔄️transform-canvas/🧪️tests/🧫️fixtures/🔣️.json'

def old(nodes, target, inherited=False):
    for node in nodes:
        if node['id'] == target:
            return node['locked'] or inherited
        found = old(node['children'], target, inherited or node['locked'])
        if found is not None:
            return found
    return None

def flatten(nodes):
    for node in nodes:
        yield node
        yield from flatten(node['children'])

def node(index, locked=False, children=None):
    return {'id': index, 'locked': locked, 'children': children or []}

for case in json.loads(fixture.read_text())['locks']:
    tree = [node(0, case['group'], [node(1, case['child'])])]
    assert any(old(tree, n['id']) for n in flatten(tree)) == case['refused']
    assert any(n['locked'] for n in flatten(tree)) == case['refused']

for bits in itertools.product((False, True), repeat=5):
    tree = [node(0, bits[0], [node(1, bits[1], [node(2, bits[2])]), node(3, bits[3])]), node(4, bits[4])]
    assert any(old(tree, n['id']) for n in flatten(tree)) == any(n['locked'] for n in flatten(tree))

for size in (32, 128, 512, 1024):
    old_visits = size * (size + 1) // 2
    new_visits = size
    print(f'{size} unlocked root layers: old search visits {old_visits}; single walk visits {new_visits}')
print('PASS: shared cases and 32 nested lock configurations')
