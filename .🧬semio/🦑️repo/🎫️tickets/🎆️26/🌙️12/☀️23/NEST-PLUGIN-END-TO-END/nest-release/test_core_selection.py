"""Exercise published native core receipts against independent gzip/hash and SQLite checks."""
import copy
import gzip
import hashlib
import json
from pathlib import Path
import sqlite3
import tempfile
import unittest
from verify import selected_cores, verify_native_cores, verify_published_cores

HERE = Path(__file__).parent
FIXTURE = json.loads((HERE / 'core-selection.json').read_text(encoding='utf-8'))

def row(path, data):
    return {'path': path, 'bytes': len(data), 'sha256': hashlib.sha256(data).hexdigest()}

def receipt(mode):
    raw = [row(c['name'], bytes.fromhex(c['rawHex'])) for c in FIXTURE['cores']]
    optimized = [{'core': c['name'], 'observation': {'key': {'inputs': {'core': raw[i]['sha256']}},
                   'files': [row('core.wasm', bytes.fromhex(c['selectedHex']))]}}
                 for i, c in enumerate(FIXTURE['cores'])] if mode == 'applied' else []
    return {'profile': 'release', 'optimization': mode, 'transpile': {'key': {'tools': {'base': FIXTURE['base']}}, 'files': raw}, 'optimized': optimized}

def native(selected):
    return [{'version': 1, 'variant': variant, 'owner': 'os-dev:local-site-candidate:' + variant + ':react',
             'nativeCores': [{'pluginId': 'nest', 'file': key, 'bytes': value['bytes'], 'sha256': value['sha256']} for key, value in selected.items()]}
            for variant in ('nest2d', 'nest3d')]

class CoreSelection(unittest.TestCase):
    def test_selected_receipts_and_compressed_payloads(self):
        for mode in ('applied', 'omitted'):
            with self.subTest(mode=mode):
                result = selected_cores(receipt(mode))
                with sqlite3.connect(':memory:') as db:
                    db.execute('create table expected(name text, bytes integer, digest text)')
                    for entry in FIXTURE['cores']:
                        data = bytes.fromhex(entry['selectedHex' if mode == 'applied' else 'rawHex'])
                        db.execute('insert into expected values (?,?,?)', (entry['name'], len(data), hashlib.sha256(data).hexdigest()))
                    expected = {name: (size, digest) for name, size, digest in db.execute('select name, bytes, digest from expected')}
                actual = {name: (item['bytes'], item['sha256']) for name, item in result.items()}
                self.assertEqual(actual, expected)
                verify_native_cores(actual, native(result))
                generated = HERE.parent / '🗑️generated'
                generated.mkdir(exist_ok=True)
                with tempfile.TemporaryDirectory(dir=generated) as directory:
                    root = Path(directory)
                    for entry in FIXTURE['cores']:
                        data = bytes.fromhex(entry['selectedHex' if mode == 'applied' else 'rawHex'])
                        with gzip.open(root / (entry['name'] + '.gz.bin'), 'wb') as stream:
                            stream.write(data)
                    verify_published_cores(root, result)
                    with gzip.open(root / (FIXTURE['cores'][0]['name'] + '.gz.bin'), 'wb') as stream:
                        stream.write(b'\x00asm\x01\x00\x00\x00corrupt')
                    with self.assertRaises(ValueError):
                        verify_published_cores(root, result)

    def test_refuses_missing_extra_duplicate_and_wrong_bindings(self):
        original = receipt('applied')
        for mutation in ('missing', 'extra', 'duplicate', 'wrong-input', 'duplicate-raw', 'omitted-with-output'):
            bad = copy.deepcopy(original)
            if mutation == 'missing': bad['optimized'].pop()
            if mutation == 'extra': bad['optimized'][0]['core'] = 'other.core.wasm'
            if mutation == 'duplicate': bad['optimized'].append(copy.deepcopy(bad['optimized'][0]))
            if mutation == 'wrong-input': bad['optimized'][0]['observation']['key']['inputs']['core'] = 'f' * 64
            if mutation == 'duplicate-raw': bad['transpile']['files'].append(copy.deepcopy(bad['transpile']['files'][0]))
            if mutation == 'omitted-with-output': bad['optimization'] = 'omitted'
            with self.subTest(mutation=mutation), self.assertRaises(ValueError): selected_cores(bad)
        selected = selected_cores(original)
        for mutation in ('missing', 'extra', 'duplicate', 'raw-instead-of-selected'):
            observed = native(selected)
            if mutation == 'missing': observed[0]['nativeCores'].pop()
            if mutation == 'extra': observed[0]['nativeCores'].append({'pluginId': 'nest', 'file': 'extra.core.wasm', 'bytes': 8, 'sha256': 'a' * 64})
            if mutation == 'duplicate': observed[0]['nativeCores'].append(copy.deepcopy(observed[0]['nativeCores'][0]))
            if mutation == 'raw-instead-of-selected': observed[0]['nativeCores'][0]['sha256'] = original['transpile']['files'][0]['sha256']
            with self.subTest(mutation=mutation), self.assertRaises(ValueError):
                verify_native_cores({name: (item['bytes'], item['sha256']) for name, item in selected.items()}, observed)

if __name__ == '__main__': unittest.main()
