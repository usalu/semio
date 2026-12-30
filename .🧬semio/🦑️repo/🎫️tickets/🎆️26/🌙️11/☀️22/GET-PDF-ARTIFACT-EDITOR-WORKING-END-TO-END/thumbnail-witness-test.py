import json
import importlib.util
import sys
from pathlib import Path


def compare(actual, expected):
    if not actual or min(actual['width'], actual['height']) < 8 or actual['color'] != expected['color']:
        return False
    if abs(actual['occupancy'] - expected['occupancy']) > .025:
        return False
    if expected['bounds'] is None:
        return actual['bounds'] is None and actual['occupancy'] <= .005
    return actual['bounds'] is not None and len(actual['bounds']) == 4 and all(abs(a-b) <= .04 for a, b in zip(actual['bounds'], expected['bounds']))


cases = json.loads(Path(__file__).with_name('thumbnail-witness-cases.json').read_text())
for case in cases:
    assert compare(case['actual'], case['expected']) == case['pass'], case['name']
print(f'{len(cases)} independent Python cases passed')

if len(sys.argv) > 1:
    import pymupdf
    spec = importlib.util.spec_from_file_location('witness', Path(__file__).with_name('thumbnail-witness.py'))
    witness = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(witness)
    folder = Path(sys.argv[1])
    folder.mkdir(parents=True, exist_ok=True)
    first, second = folder / 'a.pdf', folder / 'b.pdf'
    witness.fixture(first)
    witness.fixture(second)
    assert first.read_bytes() == second.read_bytes()
    witness.witness(first)
    for name, order in [('swapped', [1, 0, 2]), ('missing', [0, 1])]:
        document = pymupdf.open(first)
        document.select(order)
        path = folder / f'{name}.pdf'
        document.save(path)
        try:
            witness.witness(path)
        except AssertionError:
            pass
        else:
            raise AssertionError(f'{name} accepted')
    print('deterministic fixture and independently modified negative PDFs passed')
