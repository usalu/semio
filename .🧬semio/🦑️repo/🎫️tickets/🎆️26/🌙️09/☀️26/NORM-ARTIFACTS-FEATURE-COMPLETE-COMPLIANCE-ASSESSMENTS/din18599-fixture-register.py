from pathlib import Path
import json

base = Path('✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any')
old = 'change-element-fc'
new = 'change-element-transparent-area-ratio'
folder = '🔅' + new
path = base / '🔮️oracles/🔣️.json'
data = json.loads(path.read_text())
catalog = data['mutationCatalogs'][0]
entry = next(v for v in catalog['vectors'] if v['mutationId'] == old)
vector = {'mutationId': new, 'sourceMutationDirectoryName': folder, 'mutationDirectoryName': folder, 'scenarios': [{'id': 'apply', 'directoryName': '✅apply'}, *({'id': new + '-' + suffix, 'directoryName': dirname} for suffix, dirname in [('clear', '🧹clear'), ('noop', '🟰noop'), ('gone', '❓gone'), ('rule', '🚫rule')])]}
catalog['vectors'].insert(catalog['vectors'].index(entry) + 1, vector)
catalog['kinds'].insert(catalog['kinds'].index(old) + 1, new)
manifest = data['mutationManifests'][0]['mutations']
entry = next(v for v in manifest if v['id'] == old)
replacement = json.loads(json.dumps(entry))
replacement['id'] = new
replacement['productionDispatch']['operation'] = new
replacement['productionDispatch']['variant'] = 'ChangeElementTransparentAreaRatio'
manifest.insert(manifest.index(entry) + 1, replacement)
path.write_text(json.dumps(data, ensure_ascii=False, indent=2) + '\n')

path = base / '🧪️tests/⚡️mutate-din18599-1/🐍️.py'
text = path.read_text()
text = text.replace('    "change-element-fc",\n', '    "change-element-fc",\n    "' + new + '",\n', 1)
line = '    "change-element-fc": ("🔹change-element-fc", "✅apply"),\n'
text = text.replace(line, line + '    "' + new + '": ("' + folder + '", "✅apply"),\n', 1)
line = '    "change-element-fc-rule": ("change-element-fc", "🔹change-element-fc", "🚫rule"),\n'
extra = ''.join('    "' + new + '-' + suffix + '": ("' + new + '", "' + folder + '", "' + dirname + '"),\n' for suffix, dirname in [('clear', '🧹clear'), ('noop', '🟰noop'), ('gone', '❓gone'), ('rule', '🚫rule')])
text = text.replace(line, line + extra)
path.write_text(text)

path = base / '🧪️tests/⚡️mutate-din18599-1/🥒️.feature'
text = path.read_text()
lines = text.splitlines(keepends=True)
out = []
for line in lines:
    out.append(line)
    if '| change-element-fc-rule ' in line:
        out.extend('      | ' + new + '-' + suffix + ' | ' + folder + ' | ' + dirname + ' |\n' for suffix, dirname in [('clear', '🧹clear'), ('noop', '🟰noop'), ('gone', '❓gone'), ('rule', '🚫rule')])
    elif '| change-element-fc ' in line:
        out.append('      | ' + new + ' | ' + folder + ' | ✅apply |\n')
path.write_text(''.join(out))
