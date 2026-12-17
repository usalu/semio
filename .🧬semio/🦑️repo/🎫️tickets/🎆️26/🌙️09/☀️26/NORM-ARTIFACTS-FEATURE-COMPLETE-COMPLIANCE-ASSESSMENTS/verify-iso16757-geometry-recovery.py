from pathlib import Path
import json, math, sqlite3

ticket = Path(__file__).parent
base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/📇️iso16757/🏅️standards/🔖️1/🪆️subsets/✳️any')
source = (base / '🧬️schema/📸️snapshot/📐️part-2-geometry/🦀️.rs').read_text()
solid = (base / '🧬️schema/📸️snapshot/📐️part-2-geometry/🧊️solid-volume/🦀️.rs').read_text()
assert 'pub fn count_shape_occurrences' in source and 'visit_shape(catalogue, geometry_id, max_nodes, progress' in source
assert 'checked_add(1).ok_or(OccurrenceCountError::Overflow)' in source
assert "pub fn static_symbolic_xy<'a>(node: &'a GeometryNode, catalogue: &'a GeometryCatalogue)" in solid
for phrase in ['active.insert(id)', 'active.remove(id)', 'object.parameter_bindings.is_empty()', 'catalogue.objects.get(id)?', 'remaining.checked_sub(1)?']:
    assert phrase in solid, phrase

# Execute only the independent SQLite oracle from the established witness, without starting its compiler.
witness = (ticket / 'verify-iso16757-occurrences.py').read_text()
namespace = {'__file__': str(ticket / 'verify-iso16757-occurrences.py')}
exec(witness[:witness.index('def rust_string')], namespace)
for case in namespace['cases']:
    assert namespace['sqlite_result'](case) == case['expected'], case['name']
print(len(namespace['cases']), 'occurrence vectors agree with SQLite; reference source guards pass')

vectors = json.loads((base / '🧬️schema/💡️inferences/⚖️checks/🔄️part5/📏️symbolic-plane/🧪️.json').read_text())
cases = [v for v in vectors if v['id'].startswith('reference-') or v['id'] == 'unresolved']
for case in cases:
    node, z, tilt, seen = case['geometry'], 0.0, 0.0, set()
    while node['node'] in ('reference', 'transform'):
        if node['node'] == 'transform':
            z += node['translation'][2]
            tilt += math.radians(node['rotationDeg'][0])
            node = node['child']
        else:
            ident = node['geometryId']
            if ident != 'target' or ident in seen or case.get('targetBound') or 'target' not in case:
                node = None
                break
            seen.add(ident)
            node = case['target']
    if node is None:
        actual = 'UnverifiedBasis'
    else:
        dims = node['parameters']
        db = sqlite3.connect(':memory:')
        db.execute('create table corners(y real, z real)')
        db.executemany('insert into corners values (?, ?)', [(y, depth) for y in (0, dims['height']) for depth in (0, dims['depth'])])
        extent = db.execute('select max(abs(? + y * ? + z * ?)) from corners', (z, math.sin(tilt), math.cos(tilt))).fetchone()[0]
        actual = 'Pass' if extent <= 1e-12 else 'Fail'
    assert actual == case['expected'], (case['id'], actual)
print(len(cases), 'symbolic reference vectors agree with SQLite coordinate oracle')
