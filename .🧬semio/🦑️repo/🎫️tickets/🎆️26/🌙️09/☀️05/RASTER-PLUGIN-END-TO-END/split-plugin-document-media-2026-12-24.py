"""✂️ Moves the media export of `plugin-document-media` into `plugin-media-export` and replaces its duplicated whole-document media artifact with `plugin-media-artifact`."""
import os, re, json, shutil

ROOT = '/private/tmp/l3'
PLUGIN = '🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin'
DOC = f'{PLUGIN}/🗃️document'
MEDIA = f'{PLUGIN}/🎞️media'
NEW = f'{MEDIA}/📤️export/📦️packages/🦀️rust'


def path(p):
    return os.path.join(ROOT, p)


def read(p):
    return open(path(p), encoding='utf-8').read()


def write(p, s):
    os.makedirs(os.path.dirname(path(p)), exist_ok=True)
    open(path(p), 'w', encoding='utf-8').write(s)


def change(p, *pairs):
    s = read(p)
    for old, new in pairs:
        assert s.count(old) == 1, (p, old, s.count(old))
        s = s.replace(old, new)
    write(p, s)


os.makedirs(path(f'{MEDIA}/📤️export'), exist_ok=True)
os.rename(path(f'{MEDIA}/🦀️.rs'), path(f'{MEDIA}/📤️export/🦀️.rs'))
export = f'{MEDIA}/📤️export/🦀️.rs'
s = read(export)
s = s.replace('use crate::original_rejection_lifecycle;\nuse crate::original_worker_lifecycle;\n', 'use semio_plugin_document_media::{original_rejection_lifecycle, original_worker_lifecycle, poll_step};\n')
s = s.replace('crate::poll_step(', 'poll_step(')
assert 'crate::' not in s.replace('$crate::', '')
at = s.index('use semio_plugin_decl_media')
s = s[:at] + '#[path = "../⚠️turn/🦀️.rs"]\npub mod media_operation_refusal;\n\n' + s[at:]
write(export, s)

doc = f'{DOC}/🦀️.rs'
change(doc,
    ('pub(crate) fn poll_step(', 'pub fn poll_step('),
    ('use envelope_decode_and_ingress::original_worker_lifecycle;', 'pub use envelope_decode_and_ingress::original_worker_lifecycle;'),
    ('#[path = "../🎞️media/🦀️.rs"]\npub mod media_export;\n#[path = "../🎞️media/⚠️turn/🦀️.rs"]\npub mod media_operation_refusal;\n#[path = "🛬️lifted/🧩️app/🦀️.rs"]\npub mod lifted_app;\npub use lifted_app::*;\n', 'pub use semio_plugin_media_artifact::*;\n'),
    ('store replacement, composition pins and document archive loads.', 'store replacement, composition pins and document archive loads, with the whole-document media artifact of `plugin-media-artifact`.'))
ingress = f'{DOC}/📨️envelope-decode-and-ingress/🦀️.rs'
change(ingress, ('pub(crate) fn original_worker_lifecycle(', '/// 👷️ Runs one close turn of a mounted worker owner under the caller\'s grant.\npub fn original_worker_lifecycle('))
shutil.rmtree(path(f'{DOC}/🛬️lifted'))

document_manifest = f'{DOC}/📦️packages/🦀️rust/Cargo.toml'
change(document_manifest, ('archive loads and media export of the plugin SDK', 'archive loads of the plugin SDK'))


def sources(folder):
    for base, _, names in os.walk(path(folder)):
        if '🧪️tests' in base:
            continue
        for name in names:
            if name.endswith('.rs'):
                yield open(os.path.join(base, name), encoding='utf-8').read()


document = '\n'.join(sources(DOC))
s = read(document_manifest)
dropped = []
for line in s.split('\n'):
    found = re.match(r'([A-Za-z0-9_-]+) = \{', line)
    if not found or line.startswith('semio-framework-job = ') or found.group(1) == 'semio-plugin-media-artifact':
        continue
    if not re.search(r'\b%s\b' % found.group(1).replace('-', '_'), document) and '[dev-dependencies]' not in s[:s.index(line)]:
        dropped.append(found.group(1))
print('dropped from document-media:', dropped)
s = '\n'.join(line for line in s.split('\n') if not any(line.startswith(name + ' = ') for name in dropped))
write(document_manifest, s)


def dependency(name, at):
    return f'{name} = {{ path = "{os.path.relpath(at, NEW)}" }}\n'


FRAMEWORK = '🧰️framework/🔨️modules'
write(f'{NEW}/Cargo.toml', '''[package]
workspace = "''' + '/'.join(['..'] * (NEW.count('/') + 1)) + '''"
name = "semio-plugin-media-export"
version = "0.1.0"
edition = "2021"
rust-version.workspace = true
description = "Media exports and segmented downloads of the plugin SDK"

[package.metadata.semio]
role = "framework"
id = "plugin-media-export"

[package.metadata.semio.rust-source-boundary]
maxSourceBytes = 65536
maxSourceFiles = 8
maxActiveLines = 1000

[lints]
workspace = true

[lib]
path = "../../🦀️.rs"

[dependencies]
''' + dependency('semio-framework', '🧰️framework/📦️packages/🦀️rust')
    + dependency('semio-framework-job', f'{FRAMEWORK}/🧵️job/📦️packages/🦀️rust')
    + dependency('semio-framework-job-worker', f'{FRAMEWORK}/🧵️job/👷️worker/📦️packages/🦀️rust')
    + dependency('semio-framework-value', f'{FRAMEWORK}/🌱️value/📦️packages/🦀️rust')
    + dependency('semio-framework-value-derive', f'{FRAMEWORK}/🌱️value/✨️derive/📦️packages/🦀️rust')
    + dependency('semio-plugin-decl-app', f'{PLUGIN}/📜️declaration/🧩️app/📦️packages/🦀️rust')
    + dependency('semio-plugin-decl-media', f'{PLUGIN}/📜️declaration/🎞️media/📦️packages/🦀️rust')
    + dependency('semio-plugin-document-media', f'{DOC}/📦️packages/🦀️rust')
    + dependency('semio-plugin-operation', f'{PLUGIN}/♻️cancellation/📦️packages/🦀️rust')
    + dependency('semio-plugin-ownership', f'{PLUGIN}/🏛️ownership/🧱️owner/📦️packages/🦀️rust'))

changed = []
for base, folders, names in os.walk(path(PLUGIN)):
    for name in names:
        if not name.endswith('.rs'):
            continue
        file = os.path.relpath(os.path.join(base, name), ROOT)
        s = read(file)
        t = (s.replace('semio_plugin_document_media::media_export::', 'semio_plugin_media_export::')
              .replace('semio_plugin_document_media::media_export as media_export', 'semio_plugin_media_export as media_export')
              .replace('semio_plugin_document_media::media_operation_refusal', 'semio_plugin_media_export::media_operation_refusal')
              .replace('semio_plugin_document_media::lifted_app::', 'semio_plugin_document_media::'))
        if t != s:
            write(file, t)
            changed.append(file)
print('callers:', *changed, sep='\n  ')

for owner in [f'{PLUGIN}/📦️packages/🦀️rust/Cargo.toml', f'{PLUGIN}/🧵️instance/📄️docs/📦️packages/🦀️rust/Cargo.toml', f'{PLUGIN}/🧵️instance/👷️jobs/📦️packages/🦀️rust/Cargo.toml']:
    s = read(owner)
    line = next(line for line in s.split('\n') if line.startswith('semio-plugin-document-media = '))
    at = os.path.relpath(NEW, os.path.dirname(owner))
    write(owner, s.replace(line + '\n', line + f'\nsemio-plugin-media-export = {{ path = "{at}" }}\n', 1))

tail = '🔨️modules/🔌️plugin/🎞️media/📤️export/📦️packages/🦀️rust'
for workspace, prefix in [('Cargo.toml', '🧰️framework/🛍️products/💻️os/'), ('🧰️framework/Cargo.toml', '🛍️products/💻️os/')]:
    anchor = f'    "{prefix}🔨️modules/🔌️plugin/🎞️media/📦️packages/🦀️rust",\n'
    change(workspace, (anchor, anchor + f'    "{prefix}{tail}",\n'))

owners = '📋️build-owners.json'
anchor = '    {\n      "name": "semio-plugin-media-artifact",\n'
change(owners, (anchor, f'    {{\n      "name": "semio-plugin-media-export",\n      "root": "{NEW}",\n      "manifest": "{NEW}/Cargo.toml",\n      "packages": []\n    }},\n' + anchor))
json.loads(read(owners))
