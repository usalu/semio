'''🧪 Verify fleet source matching against language-neutral wire cases.'''
import importlib.util
import json
import os
from pathlib import Path
from unittest.mock import patch

root = Path(__file__).parent
spec = importlib.util.spec_from_file_location('watch', root / 'watch-native-scene-worker.py')
watch = importlib.util.module_from_spec(spec)
spec.loader.exec_module(watch)

class Sample:
    def __init__(self, path):
        self.path = path
    def is_file(self):
        return self.path == 'sample'
    def read_bytes(self):
        return b'abc'

for case in json.loads((root / 'native-worker-mesh-cases.json').read_text()):
    with patch.object(watch, 'Path', Sample):
        try:
            actual = watch.compare_mesh_rows(['sample'], case['rows'], case['rest'])
        except ValueError:
            assert case.get('error'), case['name']
        else:
            assert not case.get('error') and actual == case['different'], case['name']
with patch.object(watch, 'Path', lambda path: Sample('directory')):
    assert watch.compare_mesh_rows(['sample'], [json.loads((root / 'native-worker-mesh-cases.json').read_text())[0]['rows'][0]], []) == ['sample']
print('13 mesh cases passed')
