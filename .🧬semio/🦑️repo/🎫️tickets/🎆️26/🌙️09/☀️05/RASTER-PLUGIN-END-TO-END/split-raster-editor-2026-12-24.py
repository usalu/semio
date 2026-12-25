"""✂️ Splits the export work, store preparation and concurrency modules of the raster editor into their own crates."""
import os, re, json, sys

ROOT = '/private/tmp/l3'
ART = '✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster'
SUB = '🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor'
ED = f'{ART}/{SUB}'
PRE = 'semio-s-artifact-raster-raster-editor'


def path(p):
    return os.path.join(ROOT, p)


def read(p):
    return open(path(p), encoding='utf-8').read()


def write(p, s):
    os.makedirs(os.path.dirname(path(p)), exist_ok=True)
    open(path(p), 'w', encoding='utf-8').write(s)


def swap(p, old, new, count=1):
    s = read(p)
    assert s.count(old) == count, (p, old, s.count(old))
    write(p, s.replace(old, new))


def ident(name):
    return name.replace('-', '_')


def manifest(folder, name, description, dependencies, dev=()):
    up = '/'.join(['..'] * (folder.count('/') + 1 - ART.count('/') - 1))
    body = f'[package]\nworkspace = "{up}"\nname = "{name}"\nversion.workspace = true\nedition.workspace = true\nrust-version.workspace = true\ndescription = "{description}"\n\n[package.metadata.semio]\nrole = "library"\n\n[lints]\nworkspace = true\n\n[lib]\npath = "../../🦀️.rs"\n\n[dependencies]\n'
    for one in dependencies:
        body += one + ' = { workspace = true }\n' if isinstance(one, str) else f'{one[0]} = {{ path = "{os.path.relpath(one[1], folder)}" }}\n'
    if dev:
        body += '\n[dev-dependencies]\n' + ''.join(f'{one} = {{ workspace = true }}\n' for one in dev)
    write(f'{folder}/Cargo.toml', body)


EXPORT, STORE, TOUCH = f'{PRE}-export-work', f'{PRE}-store-preparation', f'{PRE}-concurrency'
CRATES = {EXPORT: f'{SUB}/📤️export/🧵️work/📦️packages/🦀️rust', STORE: f'{SUB}/📬️store-preparation/📦️packages/🦀️rust', TOUCH: f'{SUB}/🤝️concurrency/📦️packages/🦀️rust'}
LOAN = '🧰️framework/🔨️modules/🌱️value/🛬️decode/♻️retirement/🔁️loan/📦️packages/🦀️rust'

manifest(f'{ART}/{CRATES[EXPORT]}', EXPORT, 'Retained export work of the raster editor: image and layer file bytes as bounded pages', [
    'semio-framework-pixels-export', 'semio-framework-pixels-export-scale', 'semio-framework-value', 'semio-framework-value-derive', 'semio-plugin',
    'semio-s-artifact-raster-raster-io', 'semio-s-artifact-raster-raster-io-formats', 'semio-s-artifact-raster-raster-model'])
manifest(f'{ART}/{CRATES[STORE]}', STORE, 'Store preparation and history replay of one raster edit', [
    'semio-framework-job', 'semio-framework-value', 'semio-framework-value-derive', 'semio-framework-value-native-owned', ('semio-framework-value-native-decoding-loan', LOAN),
    'semio-os-kernel', 'semio-s-artifact-raster-raster-host', 'semio-s-artifact-raster-raster-model', 'semio-s-artifact-raster-raster-mutations'])
manifest(f'{ART}/{CRATES[TOUCH]}', TOUCH, 'What each raster edit touches, and the grid correction of concurrent image edits', [
    'semio-framework', 'semio-framework-pack-json', 'semio-os-kernel', 'semio-s-artifact-raster-raster-model', 'semio-s-artifact-raster-raster-mutations'], ['serde_json'])

export = f'{ED}/📤️export/🦀️.rs'
swap(export, '#[path="🧵️work/🦀️.rs"]\nmod original_work;\npub use original_work::{DocumentExport, ImageExportWork};\n',
     f'pub use {ident(EXPORT)}::{{DocumentExport, ImageExportWork, BASE64_INPUT_BYTES}};\nuse {ident(EXPORT)}::pay_export_work;\n')
s = read(export)
start = s.index('fn pay_export_work(')
end = s.index('\n}\n', start) + 3
pay = s[start:end]
s = s[:start] + s[end:].lstrip('\n')
line = 'pub const BASE64_INPUT_BYTES:usize=ArtifactOutputChunks::CHUNK_BYTES/4*3;\n'
assert line in s
write(export, s.replace(line, ''))

work = f'{ED}/📤️export/🧵️work/🦀️.rs'
s = read(work).replace('super::BASE64_INPUT_BYTES', 'BASE64_INPUT_BYTES').replace('super::pay_export_work', 'pay_export_work')
marker = 'fn fault(message:&\'static str)'
head = '/// 📄️ Raw bytes one base64 output page holds.\npub const BASE64_INPUT_BYTES:usize=ArtifactOutputChunks::CHUNK_BYTES/4*3;\n/// ⛽️ Books `work` units on the caller\'s effect, or refuses the export.\npub ' + pay
assert marker in s
write(work, s.replace(marker, head + marker))

editor = f'{ED}/🦀️.rs'
swap(editor, '#[path = "📬️store-preparation/🦀️.rs"]\nmod store_preparation;\n', '')
swap(editor, 'use store_preparation::*;\n', '')

store = f'{ED}/📬️store-preparation/🦀️.rs'
swap(store, 'use super::*;\nuse crate::modes::edit;\n',
     '\nextern crate semio_os_kernel as protocol;\nextern crate semio_os_kernel as store;\n\n')
s = read(store)
s = s.replace('pub(super) type RasterRetirementDemand', 'type RasterRetirementDemand').replace('pub(super) fn raster_preparation_nested', 'fn raster_preparation_nested')
swap_to = '/// 📬️ The document lane'
assert swap_to in s
s = s.replace(swap_to, '/// 🧮️ Layers and assets one retained raster edit or command may carry.\npub const RASTER_RETAINED_WORK_ITEMS: usize = 4_096;\n\n' + swap_to)
s = s.replace('pub(super) struct RasterStorePreparationFactory;', 'pub struct RasterStorePreparationFactory;').replace('pub(super) ', '')
write(store, s)

retained = f'{ED}/🧵️retained-commands/🦀️.rs'
swap(retained, 'pub(super) const RASTER_RETAINED_WORK_ITEMS: usize = 4_096;', f'pub(super) use {ident(STORE)}::RASTER_RETAINED_WORK_ITEMS;')

init = f'{ED}/🌱️initialization/🦀️.rs'
swap(init, ',store_preparation::RasterStorePreparationFactory};', f'}};\nuse {ident(STORE)}::RasterStorePreparationFactory;')

app = f'{ED}/🖥️app/🦀️.rs'
swap(app, '#[path="../🤝️concurrency/🦀️.rs"]\nmod concurrency;\n', f'use {ident(TOUCH)} as concurrency;\nuse {ident(STORE)}::RasterStorePreparationFactory;\n')

touch = f'{ED}/🤝️concurrency/🦀️.rs'
s = read(touch)
at = re.search(r'^use ', s, re.M).start()
write(touch, s[:at] + 'extern crate semio_os_kernel as protocol;\n\n' + s[at:])

workspace = f'{ART}/Cargo.toml'
s = read(workspace)
anchor = f'    "{SUB}/🫙️image-tiles/📦️packages/🦀️rust",\n'
assert s.count(anchor) >= 1
s = s.replace(anchor, anchor + ''.join(f'    "{folder}",\n' for folder in CRATES.values()), 1)
table = f'[workspace.dependencies.{PRE}-image-tiles]\n'
assert table in s
s = s.replace(table, ''.join(f'[workspace.dependencies.{name}]\npath = "{folder}"\n\n' for name, folder in CRATES.items()) + table)
write(workspace, s)

own = f'{ED}/📦️packages/🦀️rust/Cargo.toml'
anchor = f'{PRE}-image-tiles = {{ workspace = true }}\n'
swap(own, anchor, anchor + ''.join(f'{name} = {{ workspace = true }}\n' for name in CRATES))

script = f'{ART}/📦️packages/🦀️rust/📜️script.ts'
swap(script, f'"{PRE}-image-store", ', f'"{PRE}-image-store", ' + ''.join(f'"{name}", ' for name in CRATES))

owners = '📋️build-owners.json'
s = read(owners)
anchor = f'    {{\n      "name": "{PRE}-image-tiles",\n'
assert s.count(anchor) == 1
entries = ''.join(f'    {{\n      "name": "{name}",\n      "root": "{ART}/{folder}",\n      "manifest": "{ART}/{folder}/Cargo.toml",\n      "packages": []\n    }},\n' for name, folder in CRATES.items())
write(owners, s.replace(anchor, entries + anchor))
json.loads(read(owners))
