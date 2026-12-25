"""🪺️ Puts the registrations of nest back into a tree: nest-register.py [root, default the current folder]. Idempotent; other writers' content is kept."""
import json, pathlib, re, sys

root = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else '.').resolve()
C, P = '🧩️compositions/🪺️nest', '✏️s/🔌️plugins/🪺️nest'
changed = []


def write(path, text):
    if path.read_text(encoding='utf-8') != text:
        path.write_text(text, encoding='utf-8')
        changed.append(path.relative_to(root).as_posix())


def array_add(text, start, entry, indent):
    """📎️ Adds a quoted entry to the array that begins at `start`, keeping the file's layout."""
    end = text.index(']', start)
    if f'"{entry}"' in text[start:end]:
        return text
    head = text[:end].rstrip()
    comma = '' if head.endswith((',', '[')) else ','
    closing = text[len(head):end]
    return f'{head}{comma}\n{indent}"{entry}"{"," if head.endswith(",") else ""}{closing}{text[end:]}'


hub = root / '🌎️hub/Cargo.toml'
text = hub.read_text(encoding='utf-8')
apps = ('📦️packages', '✏️editor/📦️packages', '👁️viewer/📦️packages')
# 🧊️ nest3d is registered only where its composition exists, so a 2D-only copy stays buildable.
DIMS = [('2d', '◻️2d')] + ([('3d', '🧊️3d')] if (root / '🌎️hub' / C / '🗃️apps/🧊️3d/📦️packages/🦀️rust/Cargo.toml').is_file() else [])
members = [f'{C}/📦️packages/🦀️rust', f'{C}/🧩️component/📦️packages/🦀️rust', f'{C}/🗃️apps/📦️packages/🦀️rust'] + [f'{C}/🗃️apps/{folder}/{d}/🦀️rust' for _, folder in DIMS for d in apps]
for member in members:
    text = array_add(text, re.search(r'^members = \[', text, re.M).end() - 1, member, '    ')
lines = [f'semio-hub-nest = {{ path = "{C}/📦️packages/🦀️rust" }}', f'semio-hub-nest-apps = {{ path = "{C}/🗃️apps/📦️packages/🦀️rust" }}']
lines += [f'semio-hub-nest-nest{dim}-{name} = {{ path = "{C}/🗃️apps/{folder}/{d}/🦀️rust" }}' for dim, folder in DIMS for name, d in zip(('registration', 'editor-app', 'viewer-app'), apps)]
lines += [f'semio-s-artifact-nest-{dim} = {{ path = "../{P}/🗿️artifacts/{folder}/📦️packages/🦀️rust" }}' for dim, folder in DIMS]
missing = [line for line in lines if not re.search(rf'^{re.escape(line.split(" = ")[0])} *=', text, re.M)]
if missing:
    first = re.search(r'^semio-hub-[a-z0-9-]+ *= *\{', text, re.M)
    text = text[:first.start()] + '\n'.join(missing) + '\n' + text[first.start():]
write(hub, text)

for manifest in ('Cargo.toml', '✏️s/Cargo.toml'):
    path = root / manifest
    text = path.read_text(encoding='utf-8')
    match = re.search(r'^exclude = \[', text, re.M)
    if match:
        prefix = '' if manifest == 'Cargo.toml' else '../'
        base = P if manifest == 'Cargo.toml' else P.removeprefix('✏️s/')
        for entry in (base, f'{base}/🗿️artifacts/◻️2d', f'{base}/🗿️artifacts/🧊️3d'):
            text = array_add(text, match.end() - 1, entry, '    ')
        write(path, text)

for manifest, prefix in (('✏️s/package.json', '🔌️plugins/'), ('🌎️hub/package.json', '../✏️s/🔌️plugins/'), ('🏢️semio-tech/package.json', '../✏️s/🔌️plugins/'), ('♻️mit-bestand/package.json', '../✏️s/🔌️plugins/')):
    path = root / manifest
    if not path.is_file():
        continue
    text = path.read_text(encoding='utf-8')
    match = re.search(r'"workspaces": \[', text)
    if match:
        for _, folder in DIMS:
            text = array_add(text, re.search(r'"workspaces": \[', text).end() - 1, f'{prefix}🪺️nest/🗿️artifacts/{folder}/📦️packages/🟦️typescript', '    ')
        write(path, text)

NAMES = {
    'members-of-plugins': ['🪺️nest'], 'members-of-hub-compositions': ['🪺️nest'], 'members-of-engine': ['◻️planar', '🧊️spatial', '🏛️foundation', '🔷️geometry', '🔷️solid'],
    'members-of-members-of-engine': '✂️cuts ✅️verify 🏗️construct 💥️collision 💾️checkpoint 📐️shape 🗜️compiled 🧠️search 🧩️problem 📐️trig 🎛️nester 💾️codec 📋️problem 📐️math 📦️boxes 🔁️search 🔍️verify 🗜️voxels 🧱️shape 🧾️layout 🪺️nester 🌍️world 🪚️guillotine 🗿️model 🧺️load 📍️place 🧲️snap'.split(),
    'members-of-io': ['🧵️mesh-formats'], 'members-of-tests': ['⚖️properties', '🏁️bench', '🔮️oracle', '🧫️fixtures'],
}
taxonomy = root / '🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🔣️taxonomy.json'
text = taxonomy.read_text(encoding='utf-8')
for key, names in NAMES.items():
    match = re.search(rf'"{re.escape(key)}": \{{.*?"memberNames": \[', text, re.S)
    if not match:
        continue
    for name in names:
        text = array_add(text, match.end() - 1, name, '          ')
json.loads(text)
write(taxonomy, text)

launch = root / '.claude/launch.json'
if launch.is_file():
    text = launch.read_text(encoding='utf-8')
    for dim, port in [('2d', 6046), ('3d', 6047)][:len(DIMS)]:
        if f'nest-nest{dim}-react' in text:
            continue
        entry = {'name': f'nest-nest{dim}-react', 'runtimeExecutable': 'repo', 'runtimeArgs': ['run', f'@semio-tech/framework-os-dev:dev-nest{dim}-react-prototype', '--parallel=1', '--language=en'], 'port': port}
        end = text.rindex(']')
        head = text[:end].rstrip()
        text = f'{head},\n    {json.dumps(entry)}\n  {text[end:]}'
        json.loads(text)
    write(launch, text)

print('\n'.join(changed) or 'nothing to restore')
