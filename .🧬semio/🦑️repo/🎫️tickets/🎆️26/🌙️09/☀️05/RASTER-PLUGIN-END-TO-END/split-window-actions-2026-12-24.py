"""🪝️ Splits semio-renderer-wgpu-shell-window-actions in a checkout clone: python3 split-window-actions-2026-12-24.py <root>."""
import json, os, re, shutil, sys

root = sys.argv[1]
engine = '🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine'
wgpu = engine + '/🎯️targets/🧊️wgpu'
shell = engine + '/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu'
staging = shell + '/📥️staging'
old_dir = wgpu + '/🪝️shell-window-actions'
old_name = 'semio-renderer-wgpu-shell-window-actions'
old_ident = old_name.replace('-', '_')

def at(path):
    return os.path.join(root, path)

def read(path):
    with open(at(path), encoding='utf-8') as handle:
        return handle.read()

def write(path, text):
    os.makedirs(os.path.dirname(at(path)), exist_ok=True)
    with open(at(path), 'w', encoding='utf-8') as handle:
        handle.write(text)

def replace(path, old, new, count=1):
    text = read(path)
    assert text.count(old) == count, (path, old, text.count(old))
    write(path, text.replace(old, new))

def move(source, target):
    assert os.path.exists(at(source)) and not os.path.exists(at(target)), (source, target)
    os.makedirs(os.path.dirname(at(target)), exist_ok=True)
    os.rename(at(source), at(target))

crates = {
    'host-intake': '📥️shell-host-intake',
    'document-policy': '🛂️shell-document-policy',
    'folder-restore': '🗃️shell-folder-restore',
    'settle': '🫀️shell-settle',
}
name = {key: f'semio-renderer-wgpu-shell-{key}' for key in crates}
ident = {key: value.replace('-', '_') for key, value in name.items()}

sources = {
    'host-intake': [('🪝️window-actions/🖱️pointer-input', '📥️host-intake/🖱️pointer-input'), ('🪝️window-actions/🎨️theme-file-import-and-accessibility', '📥️host-intake/🎨️theme-file-import')],
    'document-policy': [('🪝️window-actions/🔖️identity-and-types', '🛂️document-policy/🔖️identity-and-types')],
    'settle': [('🪝️window-actions/🏛️space-admin-and-settle', '🫀️settle/🧯️boot-selection-and-watchdog')],
}
items = {}
for key, rows in sources.items():
    for source, _ in rows:
        for found in re.findall(r'^pub (?:async )?(?:unsafe )?(?:fn|struct|enum|trait|const|static|type) ([A-Za-z_0-9]+)', read(f'{staging}/{source}/🦀️.rs'), re.M):
            items[found] = key

lib_path = old_dir + '/🦀️.rs'
lib = read(lib_path)
for key, rows in sources.items():
    for source, _ in rows:
        block = re.search(r'#\[path = "[^"]*/' + re.escape(source) + r'/🦀️\.rs"\]\nmod (\w+);\n(pub use \1::\*;\n)?', lib)
        assert block, source
        lib = lib.replace(block.group(0), '')
assert lib.count('#[path = "../../../../../🔌️plugin/🗿️artifact-access/🦀️.rs"]\nmod artifact_access;\n') == 1
lib = lib.replace('#[path = "../../../../../🔌️plugin/🗿️artifact-access/🦀️.rs"]\nmod artifact_access;\n', '')
anchor = 'use semio_renderer_wgpu_shell_history::HistoryState;\n'
lib = lib.replace(anchor, anchor + ''.join(f'use {ident[key]}::*;\n' for key in ['document-policy', 'host-intake', 'settle']))
write(lib_path, lib)

for key, rows in sources.items():
    for source, target in rows:
        move(f'{staging}/{source}', f'{staging}/{target}')

settings = f'{staging}/🪝️window-actions/⚙️settings-and-dock-persistence/🦀️.rs'
replace(settings, 'crate::artifact_access::', 'semio_os_artifact_access::', 2)

folders = f'{staging}/🪝️window-actions/📎️local-folders/🦀️.rs'
replace(folders, '#[cfg(not(target_arch = "wasm32"))]\n#[path = "📥️restore.rs"]\nmod native_restore;\n', '')
text = read(folders).replace('native_restore::', f'{ident["folder-restore"]}::')
write(folders, text)

restore_dir = f'{wgpu}/{crates["folder-restore"]}'
restore = read(f'{staging}/🪝️window-actions/📎️local-folders/📥️restore.rs')
doc = '//! 📥 Drives only bounded native journal windows through the actual Shell lease.\n'
assert restore.startswith(doc)
restore = '//! 📥️ Drives only bounded native journal windows through the actual Shell lease.\n#![cfg(not(target_arch = "wasm32"))]\n\nextern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store_sync;\n\n' + restore[len(doc):]
restore = restore.replace('include_str!("🔣️cancel.json")', 'include_str!("🧪️tests/🧫️fixtures/🔣️cancel.json")').replace('include_str!("🔣️progress.json")', 'include_str!("🧪️tests/🧫️fixtures/🔣️progress.json")')
for signature, line in [('pub fn transfer_progress', '/// 📈️ Percent of the folder record transfer shown while pages are sent.\n'), ('pub fn load_progress', '/// 📊️ Percent of the mounted load shown after the transfer finished.\n'), ('pub struct RestoreFailure', '/// 🧯️ Why a folder restore failed and which custody is still open.\n'), ('pub async fn restore(', '/// 🗃️ Streams one committed folder archive through the ingress lease and publishes it.\n')]:
    assert restore.count(signature) == 1
    restore = restore.replace(signature, line + signature)
write(f'{restore_dir}/🦀️.rs', restore)
os.remove(at(f'{staging}/🪝️window-actions/📎️local-folders/📥️restore.rs'))
for fixture in ['🔣️cancel.json', '🔣️progress.json']:
    move(f'{staging}/🪝️window-actions/📎️local-folders/{fixture}', f'{restore_dir}/🧪️tests/🧫️fixtures/{fixture}')

pointer = f'{staging}/📥️host-intake/🖱️pointer-input/🦀️.rs'
replace(pointer, '[`ShellState::arm_host_window_blur`]', '`ShellState::arm_host_window_blur`')
for key, rows in sources.items():
    for _, target in rows:
        path = f'{staging}/{target}/🦀️.rs'
        text = read(path)
        text = re.sub(r'^//! 🪝️? `shell-window-actions` staging of `[^`]+`: .*\n(//!\n//! Members of tier-1 crates .*\n)?', lambda _: f'//! {crates[key].split("shell-")[0]} `shell-{key}` source `{target.split("/")[1]}`.\n', text, count=1)
        write(path, text)

manifest_path = old_dir + '/📦️packages/🦀️rust/Cargo.toml'
manifest = read(manifest_path)

def dependency_lines(text):
    sections, current = {}, None
    for line in text.split('\n'):
        if line.startswith('['):
            current = line
            sections[current] = {}
        elif current and 'dependencies' in current and ' = ' in line:
            sections[current][line.split(' = ')[0]] = line
    return sections

sections = dependency_lines(manifest)
native = "[target.'cfg(not(target_arch = \"wasm32\"))'.dependencies]"
browser = "[target.'cfg(all(target_arch = \"wasm32\", target_os = \"unknown\"))'.dependencies]"

def own(key):
    return f'{name[key]} = {{ path = "../../../{crates[key]}/📦️packages/🦀️rust" }}'

def package(key, description, main, nat=(), web=(), dev=(), testkit=()):
    lines = ['[package]', 'workspace = "../../../../../../../../../../.."', f'name = "{name[key]}"', 'version = "0.1.0"', 'edition = "2021"', 'rust-version.workspace = true', f'description = "{description}"', '', '[package.metadata.semio]', 'role = "framework"', f'id = "os-renderer-wgpu-shell-{key}"', '', '[package.metadata.semio.rust-source-boundary]', 'maxSourceBytes = 262144', 'maxSourceFiles = 32', 'maxActiveLines = 4000', '', '[lints]', 'workspace = true', '', '[lib]', 'path = "../../🦀️.rs"', '']
    if testkit:
        lines += ['[features]', 'testkit = [%s]' % ', '.join(f'"{dep}/testkit"' for dep in testkit), '']
    for header, section, wanted in [('[dependencies]', '[dependencies]', main), (native, native, nat), (browser, browser, web), ('[dev-dependencies]', '[dev-dependencies]', dev)]:
        if wanted:
            lines.append(header)
            for dep in wanted:
                lines.append(dep if ' = ' in dep else sections[section][dep])
            lines.append('')
    directory = f'{wgpu}/{crates[key]}/📦️packages/🦀️rust'
    write(directory + '/Cargo.toml', '\n'.join(lines).rstrip('\n') + '\n')
    write(directory + '/📋️project.json', json.dumps({'name': f'@semio-tech/os-renderer-wgpu-shell-{key}-rs', 'tags': ['scope:framework', 'language:rust']}, ensure_ascii=False, indent=2) + '\n')

package('host-intake', 'Shell intake from its host: window lifecycle notes, dropped files, file pickers, media frames and theme documents',
    ['semio-renderer-wgpu-contracts', 'semio-renderer-wgpu-engine-registry', 'semio-renderer-wgpu-engine-text', 'semio-renderer-wgpu-shell-chrome-state', 'semio-renderer-wgpu-shell-prefs', 'base64', 'semio-framework', 'semio-framework-value', 'serde', 'serde_json', 'semio-ui-declaration', 'semio-ui-wgpu-input', 'ui_host'],
    web=['semio-renderer-wgpu-host-base = { path = "../../../🏛️host-base/📦️packages/🦀️rust" }'],
    testkit=['semio-renderer-wgpu-contracts', 'semio-renderer-wgpu-shell-chrome-state', 'semio-renderer-wgpu-shell-prefs'])
package('document-policy', 'Shell document rules: persistence bindings, open targets, directory commands and check-in decisions',
    ['semio-renderer-wgpu-program-bridge', 'semio-renderer-wgpu-shell-doc-open', 'semio-renderer-wgpu-shell-plugins', 'semio-renderer-wgpu-shell-prefs', 'semio-renderer-wgpu-shell-session', 'semio-renderer-wgpu-shell-sync', 'semio-framework', 'semio-framework-artifact-reference', 'semio-framework-value', 'serde_json', 'semio-ui-declaration', 'semio-ui-locale'],
    nat=['semio-os-kernel'], web=['semio-os-kernel'])
package('folder-restore', 'Native folder archive restore through bounded ingress windows', [],
    nat=['semio-framework-async', 'semio-os-kernel'], dev=['serde_json = "1.0.140"'])
package('settle', 'Shell boot program selection and the settle watchdog',
    ['semio-renderer-wgpu-shell-surfaces', 'semio-framework'])

header = {
    'host-intake': '''//! 📥️ What enters the shell from its host: window lifecycle notes, dropped files, file pickers, media frames and theme documents.

#[cfg(target_arch = "wasm32")]
use semio_renderer_wgpu_host_base::host_io_call;
use semio_renderer_wgpu_shell_chrome_state::ThemeDocument;
use semio_renderer_wgpu_shell_prefs::with_chrome_prefs;
use semio_framework_value::DslValue;
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_wgpu_input::HitKind;
use serde_json::Value;
''',
    'document-policy': '''//! 🛂️ Shell document rules: persistence bindings, open targets, directory commands and check-in decisions.

extern crate semio_os_kernel as store_sync;

use semio_renderer_wgpu_program_bridge::ProgramBridgeEntry;
use semio_renderer_wgpu_shell_doc_open::{OpenArtifactRelayTarget, wgpu_document_socket_surface};
use semio_renderer_wgpu_shell_plugins::find_dialect_app;
use semio_renderer_wgpu_shell_prefs::{ReplayRefusalReasonV1, dsl_value_as_json};
use semio_renderer_wgpu_shell_session::program_space_index;
use semio_renderer_wgpu_shell_sync::ShellSyncOwner;
use semio_framework::AppDefinition;
use semio_framework_value::DslValue;
use semio_os_kernel::os_directory::schema::space_artifact_creation::SpaceArtifactCreationCatalogV1;
use semio_os_kernel::os_directory::{DirectoryCommand, DirectorySpaceKind, DirectorySpaceRole, DirectorySpaceVisibility};
use semio_ui_declaration::layout::ActionDescriptor;
use semio_ui_locale::LocalizedLabel;
use serde_json::Value;
use std::collections::BTreeMap;
use store_sync::sync::{ArtifactActorMsg, ArtifactHost, ArtifactMailboxSender, PersistenceBinding};
''',
    'settle': '''//! 🫀️ Which program a shell boots and how long it waits for a producer to settle.

use semio_renderer_wgpu_shell_surfaces::{ShellSettleWatch, World3dComputeStatus};
use semio_framework::AppDefinition;
''',
}
for key, rows in sources.items():
    directory = f'{wgpu}/{crates[key]}'
    body = header[key]
    for index, (_, target) in enumerate(rows):
        relative = os.path.relpath(f'{staging}/{target}/🦀️.rs', directory)
        module = 'staged__' + re.sub(r'[^a-z0-9]+', '_', target.split('/')[1]).strip('_')
        body += f'#[path = "{relative}"]\nmod {module};\npub use {module}::*;\n'
    write(directory + '/🦀️.rs', body)

manifest = manifest.replace('[dependencies]\n', '[dependencies]\n' + own('document-policy') + '\n' + own('host-intake') + '\n' + own('settle') + '\n', 1)
manifest = manifest.replace(native + '\n', native + '\n' + own('folder-restore') + '\n', 1)
manifest = manifest.replace('testkit = [', f'testkit = ["{name["host-intake"]}/testkit", ', 1)
write(manifest_path, manifest)

consumers = []
for base, directories, files in os.walk(at('🧰️framework')):
    directories[:] = [d for d in directories if d not in ('target', 'node_modules', '🗑️generated')]
    if 'Cargo.toml' in files:
        path = os.path.relpath(os.path.join(base, 'Cargo.toml'), root)
        if re.search(r'^' + old_name + r' = ', read(path), re.M):
            consumers.append(path)

def split_use(match):
    indent, visibility, body = match.group(1), match.group(2) or '', match.group(3)
    entries = [e.strip() for e in body.strip().strip('{}').split(',') if e.strip()]
    groups = {}
    for entry in entries:
        item = entry.split(' as ')[0].strip()
        groups.setdefault(items.get(item, 'window-actions'), []).append(entry)
    out = []
    for key, group in groups.items():
        crate = old_ident if key == 'window-actions' else ident[key]
        inner = group[0] if len(group) == 1 else '{' + ', '.join(group) + '}'
        out.append(f'{indent}{visibility}use {crate}::{inner};')
    return '\n'.join(out)

rust = []
for base, directories, files in os.walk(at('🧰️framework')):
    directories[:] = [d for d in directories if d not in ('target', 'node_modules', '🗑️generated')]
    rust += [os.path.relpath(os.path.join(base, f), root) for f in files if f.endswith('.rs')]
changed = {}
for path in rust:
    text = read(path)
    if old_ident not in text:
        continue
    new = re.sub(r'^([ \t]*)(pub(?:\([a-z]+\))? )?use ' + old_ident + r'::(\{[^;]*\}|[A-Za-z_0-9]+(?: as \w+)?);', split_use, text, flags=re.M)
    new = re.sub(old_ident + r'::([A-Za-z_0-9]+)', lambda m: f'{ident[items[m.group(1)]] if m.group(1) in items else old_ident}::{m.group(1)}', new)
    if 'shell_window_actions as host;' in new:
        new = new.replace(f'{old_ident} as host;', f'{ident["host-intake"]} as host;')
    if new != text:
        write(path, new)
        changed[path] = sorted({key for key in crates if ident[key] + '::' in new})

facade = f'{shell}/🦀️.rs'
replace(facade, f'pub use {old_ident}::*;\n', f'pub use {old_ident}::*;\n' + ''.join(f'pub use {ident[key]}::*;\n' for key in ['document-policy', 'host-intake', 'settle']))

def closure(entry):
    seen, queue = set(), [entry]
    while queue:
        path = os.path.normpath(queue.pop())
        if path in seen or not os.path.exists(at(path)):
            continue
        seen.add(path)
        text = read(path)
        for relative in re.findall(r'#\[(?:cfg_attr\([^\]]*?, )?path = "([^"]+\.rs)"', text):
            queue.append(os.path.join(os.path.dirname(path), relative))
        for included in re.findall(r'include!\("([^"]+\.rs)"\)', text):
            queue.append(os.path.join(os.path.dirname(path), included))
    return seen

report = {}
for manifest_file in consumers:
    text = read(manifest_file)
    directory = os.path.dirname(manifest_file)
    entries = [os.path.join(directory, p) for p in re.findall(r'^path = "([^"]+\.rs)"', text, re.M)]
    used = set()
    for entry in entries:
        for source in closure(entry):
            body = read(source)
            used |= {key for key in crates if ident[key] + '::' in body}
    used -= {key for key in used if re.search(r'^' + name[key] + r' = ', text, re.M)}
    if not used:
        continue
    def add(match):
        line = match.group(0)
        extra = [line.replace(old_name + ' =', name[key] + ' =').replace('🪝️shell-window-actions', crates[key]).replace(old_name, name[key]) for key in sorted(used)]
        extra = [re.sub(r', features = \[[^\]]*\]', '', row) if 'host-intake' not in row else row for row in extra]
        return line + ''.join('\n' + row for row in extra)
    text = re.sub(r'^' + old_name + r' = .*$', add, text, flags=re.M)
    if 'host-intake' in used and re.search(r'"' + old_name + r'/testkit"', text):
        text = text.replace(f'"{old_name}/testkit"', f'"{old_name}/testkit", "{name["host-intake"]}/testkit"')
    write(manifest_file, text)
    report[manifest_file] = sorted(used)

cargo = 'Cargo.toml'
member = f'    "{old_dir}/📦️packages/🦀️rust",\n'
replace(cargo, member, member + ''.join(f'    "{wgpu}/{crates[key]}/📦️packages/🦀️rust",\n' for key in crates))

owners = read('📋️build-owners.json')
for key in crates:
    owner = f'@semio-tech/os-renderer-wgpu-shell-{key}-rs'
    names = [row['name'] for row in json.loads(owners)['owners']]
    previous = f'@semio-tech/os-renderer-wgpu-shell-window-actions-rs'
    start = owners.index(f'"name": "{previous}"')
    end = owners.index('\n    }', start) + len('\n    }')
    directory = f'{wgpu}/{crates[key]}/📦️packages/🦀️rust'
    entry = json.dumps({'name': owner, 'root': directory, 'manifest': directory + '/📋️project.json', 'packages': []}, ensure_ascii=False, indent=2).replace('\n', '\n    ')
    owners = owners[:end] + ',\n    ' + entry + owners[end:]
json.loads(owners)
write('📋️build-owners.json', owners)

lock = read('🔒️dependencies.json')
external = {}
for key in crates:
    text = read(f'{wgpu}/{crates[key]}/📦️packages/🦀️rust/Cargo.toml')
    for dep, version in re.findall(r'^(base64|serde|serde_json) = (?:\{ version = )?"([^"]+)"', text, re.M):
        external.setdefault((dep, version), []).append(f'{wgpu}/{crates[key]}/📦️packages/🦀️rust/Cargo.toml')
old_manifest = f'"{old_dir}/📦️packages/🦀️rust/Cargo.toml"'
for (dep, version), manifests in external.items():
    pattern = re.compile(r'("ecosystem": "rust",\n\s*"name": "' + dep + r'",\n\s*"version": "[^"]+",.*?"users": \[)(.*?)(\n\s*\])', re.S)
    blocks = list(pattern.finditer(lock))
    assert blocks, (dep, version)
    block = next((b for b in blocks if old_manifest in b.group(2)), blocks[0])
    users = [u.strip().rstrip(',') for u in block.group(2).split('\n') if u.strip()]
    indent = re.search(r'\n(\s*)"', block.group(2)).group(1)
    users = users + [f'"{m}"' for m in manifests if f'"{m}"' not in users]
    users.sort()
    lock = lock[:block.start(2)] + ''.join(f'\n{indent}{u},' for u in users).rstrip(',') + lock[block.end(2):]
json.loads(lock)
write('🔒️dependencies.json', lock)

fixture = f'{wgpu}/🏗️compiler/🌐️wasm/🧪️tests/🧫️fixtures/🔣️.json'
text = read(fixture)
entry = f'    {{\n      "manifest": "{old_dir}/📦️packages/🦀️rust/Cargo.toml",\n      "name": "{old_name}"\n    }}'
if entry in text:
    for key in crates:
        text = text.replace(entry, entry + f',\n    {{\n      "manifest": "{wgpu}/{crates[key]}/📦️packages/🦀️rust/Cargo.toml",\n      "name": "{name[key]}"\n    }}', 1)
    json.loads(text)
    write(fixture, text)
else:
    print('wasm fixture entry not matched')

print(json.dumps({'items': items, 'callers': changed, 'manifests': report, 'consumers': len(consumers)}, ensure_ascii=False, indent=1))
