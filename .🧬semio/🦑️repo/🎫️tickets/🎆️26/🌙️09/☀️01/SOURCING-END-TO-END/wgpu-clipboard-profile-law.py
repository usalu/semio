import json
import pathlib
import re
import sqlite3

root = pathlib.Path.cwd()
engine = pathlib.Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine')
host = engine / '🎯️targets/🧊️wgpu/🚪️host-io/🟦️.ts'
taxonomy = json.loads((root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json').read_text())
project = json.loads((root / engine / '🎯️targets/🧊️wgpu/📦️packages/🟦️typescript/📋️project.json').read_text())
contract = taxonomy['generatorContracts']['wgpu-frame-worker']
source = re.search(r'from "([^"]*clipboard-activation/🟦️\.ts)"', (root / host).read_text()).group(1)
module = (root / host.parent / source).resolve().relative_to(root).as_posix()
db = sqlite3.connect(':memory:')
for paths in (contract['packageGeneration']['browserProfile']['sourceModulePaths'], contract['inputPatterns']):
    ordered = [row[0] for row in db.execute('select distinct value from json_each(?) order by value collate binary', (json.dumps(paths),))]
    assert paths == ordered and paths.count(module) == 1
for name in ('frameWorkerSources', 'browserBootSources'):
    assert project['namedInputs'][name].count('{workspaceRoot}/' + module) == 1
assert (root / module).is_file()
print('WGPU clipboard owned source and cache inputs: PASS (SQLite binary ordering)')
