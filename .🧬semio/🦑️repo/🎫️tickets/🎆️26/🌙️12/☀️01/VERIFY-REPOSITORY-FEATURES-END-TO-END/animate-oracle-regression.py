"""🧪 Regression for the committed presentation deck and its independent mutation oracle."""
import importlib.util
import json
from pathlib import Path
import sys
import types
import unittest

sys.dont_write_bytecode = True

root = Path(__file__).resolve().parents[7]
subset = root / '✏️s/🔌️plugins/🎞️animate/🗿️artifacts/🎬️presentation/🏅️standards/🔖️1/🪆️subsets/✳️any'
module = types.ModuleType('semio_repo_test')
module.Adapter = type('Adapter', (), {})
module.Context = type('Context', (), {})
module.Outcome = type('Outcome', (), {'__init__': lambda self, projection, raw: setattr(self, 'projection', projection)})
sys.modules['semio_repo_test'] = module
spec = importlib.util.spec_from_file_location('presentation_oracle', subset / '🧪️tests/🧭️mutate-presentation-1/🐍️.py')
oracle = importlib.util.module_from_spec(spec)
spec.loader.exec_module(oracle)

class Context:
    def __init__(self, params=None):
        self.params = params or {'id': 'tile-r0-c0', 'newName': 'Lead'}

    def input_bytes(self, uri):
        if uri == 'asset://🎬️demo/🗣️.dsl.semio':
            return (subset / '🖼️assets/🎬️demo/🗣️.dsl.semio').read_bytes()
        raise AssertionError(f'Unexpected non-deck fixture: {uri}')

    def doc_json(self):
        return {'params': self.params}

class RealDeckOracle(unittest.TestCase):
    def test_real_deck_rename(self):
        result = oracle._mutate_for('rename-tile')(Context()).projection
        self.assertEqual(result['schema'], 'animate.presentation')
        self.assertEqual(result['source']['src'], '/🖼️assets/🖼️images/🏙️architecture/🏘️habitat-67.png')
        self.assertEqual(result['source']['frame'], {'x': 0.127, 'y': 0.1, 'width': 0.746, 'height': 0.75})
        self.assertEqual(result['source']['sourceAspect'], 1.4997070884592854)
        self.assertEqual(result['tiles'][0]['crop'], {'x': 0.127, 'y': 0.1, 'width': 0.1492, 'height': 0.25})
        self.assertEqual(len(result['tiles']), 15)
        self.assertEqual(result['tiles'][0]['name'], 'Lead')
        self.assertEqual(result['tiles'][1]['id'], 'tile-r0-c1')

    def test_feature_mutations_and_inverses(self):
        feature = (subset / '🧪️tests/🧭️mutate-presentation-1/🥒️.feature').read_text()
        rows = [line.strip().strip('|').split('|') for line in feature.splitlines() if line.strip().startswith('|')]
        examples = [(kind.strip(), json.loads(params.strip())) for kind, params in rows if kind.strip() != 'id']
        self.assertEqual(len(examples), 16)
        base = oracle._read_base(Context())
        for kind, params in examples:
            with self.subTest(kind=kind, params=params):
                ctx = Context(params)
                self.assertNotEqual(oracle._mutate_for(kind)(ctx).projection, base)
                self.assertEqual(oracle._inverse_for(kind)(ctx).projection, base)

    def test_source_fields_are_applied(self):
        source = oracle._read_base(Context())['source']
        frame = {'x': 0.0, 'y': 0.0, 'width': 1.0, 'height': 1.0}
        resized = oracle._mutate_for('resize-source-frame')(Context({'newFrame': frame})).projection
        self.assertEqual(resized['source'], {**source, 'frame': frame})
        replacement = {'src': '/fixture-deck.png', 'kind': 'figure', 'frame': frame, 'sourceAspect': 1.5}
        replaced = oracle._mutate_for('replace-source')(Context({'newSource': replacement})).projection
        self.assertEqual(replaced['source'], replacement)

if __name__ == '__main__':
    unittest.main()
