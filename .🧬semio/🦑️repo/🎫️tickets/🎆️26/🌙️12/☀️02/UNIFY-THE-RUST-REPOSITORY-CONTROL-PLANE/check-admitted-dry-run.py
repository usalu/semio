import hashlib
import json
from pathlib import Path
import subprocess
import sys

artifact, executable, expected = map(Path, sys.argv[1:4])
raw = artifact.read_bytes()
assert artifact.stem == hashlib.sha256(raw).hexdigest()
graph = json.loads(raw)['graph']

def target_definition(value):
    fields = ('configurations', 'continuous', 'defaultConfiguration', 'dependsOn')
    result = {key: value[key] for key in fields if key in value}
    if 'execution' in value:
        result['execution'] = {key: None for key in ('program', 'command', 'commands') if key in value['execution']}
    semio = (value.get('metadata') or {}).get('semio')
    if semio is not None:
        projected = {key: semio[key] for key in ('arguments',) if key in semio}
        mode = semio.get('buildMode') or {}
        projected['buildMode'] = {key: mode[key] for key in ('fixed',) if key in mode}
        result['metadata'] = {'semio': projected}
    return result

projects = {}
for name, project in graph['projects'].items():
    fields = {key: project[key] for key in ('root','tags') if key in project}
    projects[name] = {**fields,'targets': {name: target_definition(target) for name, target in project['targets'].items()}}
names = dict.fromkeys(name for project in projects.values() for name in project['targets'])
request = {
    'version': 1,
    'operation': 'dry-run',
    'graph': {
        'version': 1,
        'projects': projects,
        'dependencies': [{key: edge[key] for key in ('source', 'target')} for edge in graph['dependencies']],
    },
    'request': {
        'selection': {'operation': 'run', 'task': '@semio-tech/repo-library-build-graph-rs:test', 'mode': 'prototype'},
        'authority': 'prototype', 'projectOrder': list(projects), 'targetOrder': list(names), 'args': [], 'excludeDependencies': False,
    },
}
encoded = json.dumps(request, ensure_ascii=False, separators=(',', ':')).encode()
child = subprocess.run([executable, '--project-build-graph-v1'], input=encoded, capture_output=True, timeout=15, check=True)
assert not child.stderr
actual = (json.dumps(json.loads(child.stdout)['plan'], ensure_ascii=False, indent=2)+'\n').encode()
assert actual == expected.read_bytes()
print(json.dumps({'artifactBytes': len(raw), 'requestBytes': len(encoded), 'outputBytes': len(actual), 'outputSha256': hashlib.sha256(actual).hexdigest()}))
