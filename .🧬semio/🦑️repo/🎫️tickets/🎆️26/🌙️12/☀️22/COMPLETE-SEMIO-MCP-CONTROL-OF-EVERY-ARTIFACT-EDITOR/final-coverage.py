#!/usr/bin/env python3
"""📋️ Per editor kind, from the source descriptors: what sample content, export, import, inference and destructive actions the final live test has to work with: python3 final-coverage.py > table (markdown)."""
import json, os
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.abspath(T + '/../../../../../../..')
rows = json.load(open(T + '/editor-roster.json'))['artifactKinds']
read = {}
def formats(app, kind, side):
    named = [k for k in app.get('artifactKinds', []) if k.get('id') == kind]
    found = set(app.get('io', {}).get(side + 'Formats', []) and [json.dumps(f) for f in app['io'][side + 'Formats']])
    for k in named:
        found |= {str(f) for f in k.get(side + 'Formats', []) + k.get(side + 'StdioKinds', [])}
    return len(found)
table = []
for row in rows:
    if not os.path.exists(os.path.join(ROOT, row['descriptor'])): continue
    d = read.setdefault(row['descriptor'], json.load(open(os.path.join(ROOT, row['descriptor']))))
    manifest = d['manifest']
    apps = [a for a in manifest['apps'] if a.get('role') == 'editor' and a['dialect']['artifactKind'] == row['artifactKind']]
    actions = [x for a in apps for x in a.get('actions', []) + a.get('commands', [])]
    inference = {s.get('inferenceSchema') for s in d.get('contributions', {}).get('inferenceServices', []) if s.get('artifactKind') == row['artifactKind']}
    destructive = [x['id'] for x in actions if (x.get('semantics', {}).get('effects', {}).get('destructive') or x.get('semantics', {}).get('effects', {}).get('external')) and x['id'] != 'setActiveExample']
    table.append((row['artifactKind'], row['owningPlugin'], len(manifest.get('examples', [])) if any(x['id'] == 'setActiveExample' for x in actions) else 0,
                  max((formats(a, row['artifactKind'], 'export') for a in apps), default=0), max((formats(a, row['artifactKind'], 'import') for a in apps), default=0), len(inference), len(destructive)))
print('| kind | plugin | examples loadable | export formats | import formats | inferences | destructive actions |\n|---|---|---|---|---|---|---|')
for line in table:
    print('| ' + ' | '.join(map(str, line)) + ' |')
names = ['no loadable example', 'no export format', 'no import format', 'no inference', 'no destructive action']
print('\n' + ' · '.join(f'{name}: {sum(line[i + 2] == 0 for line in table)} of {len(table)}' for i, name in enumerate(names)))
