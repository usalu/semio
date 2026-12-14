from pathlib import Path
import hashlib
import json
import re
import tomllib

locks = [Path(p) for p in (
    '✏️s/🔌️plugins/📏️layout/🏭️bridge/Cargo.lock',
    '✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/Cargo.lock',
    '✏️s/🧑‍💻dev/🧹️fixture-sweep/Cargo.lock',
    '🌎️hub/Cargo.lock',
)]
editor = 'semio-s-artifact-layout-layout-editor'
owner = 'semio-s-artifact-layout-layout-import-work'
page = 'semio-s-artifact-layout-layout-page-drawing'
owner_deps = ['semio-framework', 'semio-framework-job', 'semio-framework-job-payload', 'semio-framework-job-publication', 'semio-framework-value', 'semio-plugin']
page_deps = ['semio-framework', 'semio-framework-job', 'semio-framework-value', 'semio-framework-io-ports', 'semio-plugin', 'semio-s-artifact-layout-layout-editor-commands', 'semio-s-artifact-layout-layout-engine', 'semio-s-artifact-layout-layout-model', 'semio-s-artifact-layout-layout-mutations', 'semio-s-artifact-draw-drawing-editor', 'semio-s-artifact-draw-drawing-model', 'semio-s-artifact-draw-drawing-mutations']
clipboard = 'semio-s-artifact-layout-layout-clipboard-job'
def get_package(path, name):
    matches = [p for p in tomllib.loads(path.read_text())['package'] if p['name'] == name]
    assert len(matches) == 1, (path, name)
    return matches[0]
clipboard_peer = get_package(locks[2], clipboard)
assert clipboard_peer == get_package(locks[3], clipboard)
assert clipboard_peer['version'] == '0.1.0'
editor_manifest = Path('✏️s/🔌️plugins/📏️layout/🗿️artifacts/📏️layout/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/📦️packages/🦀️rust/Cargo.toml')
clipboard_manifest = editor_manifest.parent.parent.parent / '📋️clipboard/⚙️job/📦️packages/🦀️rust/Cargo.toml'
assert clipboard in tomllib.loads(editor_manifest.read_text())['dependencies']
assert set(tomllib.loads(clipboard_manifest.read_text())['dependencies']) == set(clipboard_peer['dependencies'])

def block(name, deps):
    return '[[package]]\nname = "' + name + '"\nversion = "0.1.0"\ndependencies = [\n' + ''.join(' "' + dep + '",\n' for dep in sorted(deps)) + ']\n\n'

changes = {}
preimages = {}
for path in locks:
    text = path.read_text()
    preimages[str(path.resolve())] = hashlib.sha256(text.encode()).hexdigest()
    packages = tomllib.loads(text)['package']
    by_name = {p['name']: p for p in packages}
    assert sum(p['name'] == editor for p in packages) == 1
    assert owner not in by_name and page not in by_name
    is_workspace = '🗿️artifacts/📏️layout/Cargo.lock' in str(path)
    candidate_owner = owner_deps + (['serde_json'] if is_workspace else [])
    candidate_page = list(set(page_deps + (['semio-framework-canvas', 'semio-os-kernel', 'serde_json'] if is_workspace else [])))
    for name in candidate_owner + candidate_page:
        assert name in by_name, (path, name)
    start = text.index('[[package]]\nname = "' + editor + '"')
    end = text.index('[[package]]', start + 1)
    chunk = text[start:end]
    anchor = ' "semio-s-artifact-layout-layout-model",\n'
    assert chunk.count(anchor) == 1
    assert owner not in chunk and page not in chunk
    chunk = chunk.replace(anchor, ' "' + owner + '",\n' + anchor + ' "' + page + '",\n')
    add_clipboard = clipboard not in by_name[editor]['dependencies']
    if add_clipboard:
        assert '🏭️bridge' in str(path) and clipboard not in by_name
        assert all(dep in by_name for dep in clipboard_peer['dependencies'])
        anchor = ' "semio-s-artifact-layout-layout-clipboard-core",\n'
        assert chunk.count(anchor) == 1
        chunk = chunk.replace(anchor, anchor + ' "' + clipboard + '",\n')
    text = text[:start] + chunk + text[end:]
    additions = [(owner, candidate_owner), (page, candidate_page)]
    if add_clipboard:
        additions.append((clipboard, clipboard_peer['dependencies']))
    for name, deps in additions:
        names = list(re.finditer(r'\[\[package\]\]\nname = "([^"]+)"', text))
        anchor_match = next((m for m in names if m.group(1) > name), None)
        position = anchor_match.start() if anchor_match else len(text)
        text = text[:position] + block(name, deps) + text[position:]
    parsed = tomllib.loads(text)
    found = {p['name']: p for p in parsed['package']}
    assert owner in found[editor]['dependencies'] and page in found[editor]['dependencies']
    assert set(found[owner]['dependencies']) == set(candidate_owner)
    assert set(found[page]['dependencies']) == set(candidate_page)
    changes[str(path.resolve())] = text
    print(path, 'sha256', preimages[str(path.resolve())], 'virtual bytes', len(text.encode()))
    if add_clipboard:
        assert clipboard in found[editor]['dependencies'] and found[clipboard] == clipboard_peer
        print('  repaired baseline clipboard-job drift using identical fixture-sweep and hub entries')
if '--json' in __import__('sys').argv:
    print('VIRTUAL_JSON=' + json.dumps(changes, ensure_ascii=False))
    print('PREIMAGES_JSON=' + json.dumps(preimages, ensure_ascii=False))
if '--apply' in __import__('sys').argv:
    raise RuntimeError('No write mode; review preimages and resolve the complete graph first')
