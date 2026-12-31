"""🐍️ A second reading of the fixtures in another language: every expected lock lists, for each package of our own, exactly the dependencies that tomllib reads from its manifest, and keeps every outside package of the lock before it. Usage: python3 -I 🐍️.py"""
import json, pathlib, posixpath, tomllib, unittest

FIXTURES = json.loads((pathlib.Path(__file__).parent / '🧫️fixtures' / '🔣️.json').read_text(encoding='utf8'))


def edited(edits):
    files = dict(FIXTURES['tree'])
    for path, old, new in edits:
        assert old in files[path], (path, old)
        files[path] = files[path].replace(old, new, 1)
    return files


def manifests(files):
    found = {}
    for path, text in files.items():
        if posixpath.basename(path) == 'Cargo.toml' and 'package' in (table := tomllib.loads(text)):
            found[table['package']['name']] = table
    return found


class Expected(unittest.TestCase):
    def test_every_expected_lock_says_what_the_manifests_say(self):
        for case in FIXTURES['corrections']:
            files = edited(case['edits'])
            known = manifests(files)
            for workspace, text in case['expected'].items():
                for package in tomllib.loads(text)['package']:
                    table = known[package['name']]
                    locked = set(package.get('dependencies', []))
                    declared = {name for name, value in table.get('dependencies', {}).items() if not (isinstance(value, dict) and value.get('optional'))}
                    allowed = set(table.get('dependencies', {}))
                    self.assertTrue(declared <= locked <= allowed, (case['name'], workspace, package['name'], declared, locked))
                before = tomllib.loads(files[posixpath.normpath(posixpath.join(workspace, 'Cargo.lock'))])['package']
                self.assertEqual([p for p in before if 'source' in p], [p for p in tomllib.loads(text)['package'] if 'source' in p])


if __name__ == '__main__':
    unittest.main()
