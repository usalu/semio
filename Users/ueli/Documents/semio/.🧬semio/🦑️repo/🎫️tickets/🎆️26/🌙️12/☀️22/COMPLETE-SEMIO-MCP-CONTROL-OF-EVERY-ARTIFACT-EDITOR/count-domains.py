# 🧮️ Counts, over the 100 editors of editor-roster.json, which interaction hierarchy kinds their apps declare: python3 count-domains.py
import json, os, collections
T = os.path.dirname(os.path.abspath(__file__)); ROOT = os.path.join(T, *['..'] * 7)
roster = json.load(open(os.path.join(T, 'editor-roster.json')))['artifactKinds']
kinds_per_editor, domains, editors_with = [], collections.Counter(), collections.defaultdict(set)
for row in roster:
    manifest = json.load(open(os.path.join(ROOT, row['descriptor'])))['manifest']
    found = set()
    for app in manifest['apps']:
        if app['id'] not in row['editorAppIds']: continue
        for domain in app.get('interactions') or []:
            kind = domain['hierarchy']['kind']
            found.add(kind); domains[kind] += 1; editors_with[kind].add(row['artifactKind'])
    kinds_per_editor.append((row['artifactKind'], frozenset(found)))
print('editors', len(roster))
print('domains by hierarchy', dict(domains))
print('editors with at least one domain of', {kind: len(v) for kind, v in editors_with.items()})
print('editors by combination', {'+'.join(sorted(k)) or 'none': n for k, n in collections.Counter(k for _, k in kinds_per_editor).items()})
for kind in ('uiTree', 'pathDelimited', 'topology'):
    print(kind, sorted(editors_with.get(kind, [])))
