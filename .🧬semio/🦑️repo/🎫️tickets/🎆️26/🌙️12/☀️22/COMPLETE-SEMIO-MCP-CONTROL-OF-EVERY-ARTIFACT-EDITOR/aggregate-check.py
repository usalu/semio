"""🧺️ Writes a throwaway Cargo workspace depending on the named crates, so one queued `cargo check` covers crates of many plugin workspaces.
python3 aggregate-check.py [--editors] <crate>... ; prints the manifest path.
--editors adds what the components of all editor plugins of editor-roster.json compile, the wfc, procedural and energy
editor crates, and every dependency of semio-s-declared-inference."""
import json, os, re, shutil, sys
root = '/Users/ueli/Documents/semio'
out = os.path.join(os.path.dirname(os.path.abspath(__file__)), '🗑️generated', 'G', 'aggregate')
want, found = set(sys.argv[1:]) - {'--editors'}, {}
def dependencies(manifest, table):
    body = re.search(r'^\[' + table + r'\]\n((?:(?!\[).*\n?)*)', open(manifest, encoding='utf8').read(), re.M)
    return set(re.findall(r'^([A-Za-z0-9_-]+)\s*=', body[1], re.M)) if body else set()
if '--editors' in sys.argv:
    roster = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'editor-roster.json'), encoding='utf8'))
    editors = {k['owningPlugin'] for k in roster['artifactKinds'] if k.get('editorAppIds')}
    for plugin in roster['plugins']:
        if plugin['pluginId'] in editors:
            want |= {n for n in dependencies(os.path.join(root, plugin['cratePath'], 'Cargo.toml'), 'dependencies') if n.startswith(('semio-hub-', 'semio-s-'))}
    want |= {n for n in dependencies(os.path.join(root, '✏️s/🧪️tests/💡️declared-inference/📦️packages/🦀️rust/Cargo.toml'), 'dev-dependencies') if n.startswith('semio-s-')}
    want |= {'semio-s-declared-inference', 'semio-s-artifact-energy-model-session', 'semio-s-artifact-energy-model-editor', 'semio-s-artifact-procedural-generation3d'}
    want |= {f'semio-s-artifact-wfc-{k}' for k in ('2d', '3d', 'grid2d', 'grid3d', 'bitmap')}
for folder, folders, files in (step for tree in ('✏️s', '🌎️hub') for step in os.walk(os.path.join(root, tree))):
    folders[:] = [x for x in folders if x not in ('target', 'node_modules', '.cache')]
    if 'Cargo.toml' in files:
        name = re.search(r'^\[package\][^\[]*?^name\s*=\s*"([^"]+)"', open(folder + '/Cargo.toml', encoding='utf8').read(), re.M | re.S)
        if name and name[1] in want:
            found[name[1]] = folder
os.makedirs(out, exist_ok=True)
open(out + '/lib.rs', 'w').close()
with open(out + '/Cargo.toml', 'w', encoding='utf8') as manifest:
    manifest.write('[workspace]\nresolver = "2"\n\n[package]\nname = "ticket-aggregate-check"\nversion = "0.0.0"\nedition = "2021"\npublish = false\n\n[lib]\npath = "lib.rs"\n\n[dependencies]\n')
    for name, folder in sorted(found.items()):
        manifest.write(f'{name} = {{ path = "{folder}" }}\n')
shutil.copyfile(os.path.join(root, '🌎️hub' if '--editors' in sys.argv else '', 'Cargo.lock'), out + '/Cargo.lock')
print(len(found), 'of', len(want), 'missing', sorted(want - set(found)), file=sys.stderr)
print(out + '/Cargo.toml')
