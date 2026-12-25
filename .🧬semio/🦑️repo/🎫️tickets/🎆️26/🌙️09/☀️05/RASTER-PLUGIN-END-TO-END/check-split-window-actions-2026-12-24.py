"""🔎️ Lists crates whose sources name a new shell crate without depending on it, and moved names still addressed through window-actions: python3 check-split-window-actions-2026-12-24.py <root>."""
import os, re, sys

root = sys.argv[1]
tool = open(os.path.join(os.path.dirname(os.path.abspath(__file__)), 'split-window-actions-2026-12-24.py'), encoding='utf-8').read()
exec(tool[tool.index('engine = '):tool.index('def at(path)')])
exec(tool[tool.index('def closure(entry)'):tool.index('report = {}')])

def at(path):
    return os.path.join(root, path)

def read(path):
    with open(at(path), encoding='utf-8') as handle:
        return handle.read()

keys = ['host-intake', 'document-policy', 'folder-restore', 'settle']
moved = {}
folders = {'host-intake': '📥️host-intake', 'document-policy': '🛂️document-policy', 'settle': '🫀️settle'}
for key, folder in folders.items():
    for child in os.listdir(at(f'{staging}/{folder}')):
        for found in re.findall(r'^pub (?:async )?(?:unsafe )?(?:fn|struct|enum|trait|const|static|type) ([A-Za-z_0-9]+)', read(f'{staging}/{folder}/{child}/🦀️.rs'), re.M):
            moved[found] = key

manifests, used_files = [], set()
for base, directories, files in os.walk(at('🧰️framework')):
    directories[:] = [d for d in directories if d not in ('target', 'node_modules', '🗑️generated')]
    if 'Cargo.toml' in files:
        manifests.append(os.path.relpath(os.path.join(base, 'Cargo.toml'), root))
for manifest in manifests:
    text = read(manifest)
    directory = os.path.dirname(manifest)
    paths = re.findall(r'^path = "([^"]+\.rs)"', text, re.M)
    if not paths and os.path.exists(at(directory + '/src/lib.rs')):
        paths = ['src/lib.rs']
    for entry in paths:
        for source in closure(os.path.join(directory, entry)):
            body = read(source)
            for key in keys:
                ident = f'semio_renderer_wgpu_shell_{key}'.replace('-', '_')
                crate = f'semio-renderer-wgpu-shell-{key}'
                if ident + '::' in body or ident + ' as ' in body:
                    used_files.add(source)
                    if not re.search(r'^' + crate + r' = ', text, re.M) and f'name = "{crate}"' not in text:
                        print('MISSING', key, manifest.split('🧊️wgpu/')[-1], source.split('engine/')[-1])
for base, directories, files in os.walk(at('🧰️framework')):
    directories[:] = [d for d in directories if d not in ('target', 'node_modules', '🗑️generated')]
    for name in files:
        if not name.endswith('.rs'):
            continue
        path = os.path.relpath(os.path.join(base, name), root)
        body = read(path)
        for match in re.finditer(r'semio_renderer_wgpu_shell_window_actions(?: as \w+;|::(\{[^}]*\}|\w+))', body):
            for item in re.findall(r'\w+', match.group(1) or ''):
                if item in moved:
                    print('STALE', item, path.split('engine/')[-1])
        if 'semio_renderer_wgpu_shell_' in body and path not in used_files and re.search(r'semio_renderer_wgpu_shell_(host_intake|document_policy|folder_restore|settle)', body):
            print('UNMOUNTED-CHECK', path.split('engine/')[-1])
