import json
import os
from pathlib import Path
import re
import subprocess

ticket = Path(__file__).parent
generated = ticket / '🗑️generated'
lane = generated / 'n1/debug/build/a'
fingerprint = next(lane.glob('*/fingerprint/lib-semio_os_store_sync_native.json'))
wanted = {name: mark for _, name, _, mark in json.loads(fingerprint.read_text())['deps'] if name in ('semio_framework_hash', 'semio_framework_async')}
assert len(wanted) == 2
dirs = {p.parent for p in lane.glob('*/out/*') if p.suffix in ('.rmeta', '.dylib', '.dll', '.so', '.rlib')}
externs = ['--extern', f"semio_os_store_sync_native={generated / 'libsemio_os_store_sync_native_live.rlib'}"]
framework, = lane.glob('*/out/libsemio_framework-*.rlib')
externs.extend(('--extern', f'semio_framework={framework.with_suffix(".rmeta")}', '--extern', f'semio_framework={framework}'))
tokio, = lane.glob('*/out/libtokio-*.rlib')
externs.extend(('--extern', f'tokio={tokio.with_suffix(".rmeta")}', '--extern', f'tokio={tokio}'))
for name, mark in wanted.items():
    found, = [p for p in lane.glob(f'*/fingerprint/lib-{name}') if re.fullmatch(r'[a-f0-9]{16}', p.read_text().strip()) and int.from_bytes(bytes.fromhex(p.read_text().strip()), 'little') == mark]
    artifact, = (found.parents[1] / 'out').glob(f'lib{name}-*.rlib')
    externs.extend(('--extern', f'{name}={artifact.with_suffix(".rmeta")}', '--extern', f'{name}={artifact}'))
rustc = subprocess.check_output(['rustup', 'which', '--toolchain', 'nightly-2026-07-20', 'rustc'], text=True).strip()
source = f'#[path = {json.dumps(str((ticket / "native-scoped-page.rs").resolve()), ensure_ascii=False)}] mod scope;\n#[path = {json.dumps(str((ticket / "native-original-folder-handler.rs").resolve()), ensure_ascii=False)}] mod folder_handler;\n' + (ticket / 'native-scoped-page-law.rs').read_text()
native_open=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/📂️open.rs').read_text()
start=native_open.index('pub fn native_local_documents()')
source += '\nuse std::path::PathBuf;\n' + native_open[start:]
media = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🎞️original-media/🦀️.rs').read_text()
patch = (ticket / 'native-media-effect-owner.DRAFT.patch').read_text()
record, = [part for part in re.split(r'(?m)(?=^--- a/)', patch) if part.startswith('--- a/') and part.splitlines()[0].endswith('🎞️original-media/🦀️.rs')]
for hunk in re.split(r'(?m)^@@[^\n]*\n', ''.join(record.splitlines(keepends=True)[2:]))[1:]:
    rows = [line for line in hunk.splitlines(keepends=True) if line.startswith((' ', '-', '+'))]
    before = ''.join(line[1:] for line in rows if not line.startswith('+'))
    after = ''.join(line[1:] for line in rows if not line.startswith('-'))
    assert media.count(before) == 1
    media = media.replace(before, after, 1)
media = re.sub(r'^//!.*\n', '', media, count=1)
picker_path=Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🐚️Shell/🎯️targets/🧊️wgpu/📥️staging/📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️original-picker.rs')
picker=picker_path.read_text();folder_patch=(ticket/'native-media-folder.DRAFT.patch').read_text()
record, = [part for part in re.split(r'(?m)(?=^--- a/)',folder_patch) if part.startswith('--- a/') and part.splitlines()[0].endswith('📂️doc-open/🎨️theme-file-import-and-accessibility/🎞️original-picker.rs')]
for hunk in re.split(r'(?m)^@@[^\n]*\n',''.join(record.splitlines(keepends=True)[2:]))[1:]:
    rows=[line for line in hunk.splitlines(keepends=True) if line.startswith((' ','-','+'))]
    before=''.join(line[1:] for line in rows if not line.startswith('+'));after=''.join(line[1:] for line in rows if not line.startswith('-'))
    assert picker.count(before)==1
    picker=picker.replace(before,after,1)
start=picker.index('move |owner, effects| {');end=picker.index('            }, || !worker_cancel.is_cancelled_now()',start)+len('            }')
observer=picker[start:end].replace('move |owner, effects|', 'move |owner:Option<NativeOriginalMediaEffectOwner>, effects:Vec<Effect>|', 1)
observer_law=(ticket/'native-shell-observer-law.rs').read_text().replace('__OBSERVER__',observer)
source += '\nmod native_original_media {\n' + media + '\n' + (ticket / 'native-media-folder-law.rs').read_text() + '\n' + observer_law + '\n}\n'
entry_path = Path('🧰️framework/🛍️products/💻️os/🔨️modules/📺️renderer/🧑‍🎨engine/🧱️elements/🌉️ProgramBridge/🎯️targets/🧊️wgpu/🌉️program-bridge-entry/🦀️.rs')
entry = entry_path.read_text()
record, = [part for part in re.split(r'(?m)(?=^--- a/)', patch) if part.startswith('--- a/') and part.splitlines()[0].endswith('🌉️program-bridge-entry/🦀️.rs')]
for hunk in re.split(r'(?m)^@@[^\n]*\n', ''.join(record.splitlines(keepends=True)[2:]))[1:]:
    rows = [line for line in hunk.splitlines(keepends=True) if line.startswith((' ', '-', '+'))]
    before = ''.join(line[1:] for line in rows if not line.startswith('+'))
    after = ''.join(line[1:] for line in rows if not line.startswith('-'))
    assert entry.count(before) == 1
    entry = entry.replace(before, after, 1)
start = entry.index("    pub fn deliver_original_media<'a")
end = entry.index('    pub async fn read_app_document_archive', start)
source += '\n' + (ticket / 'native-media-reentry-fixture.rs').read_text() + '\nmod program_bridge_entry { use super::*; impl ProgramBridgeEntry {\n' + entry[start:end] + '\n}}\n'
output = generated / 'performance-dec10/native-scoped-page-test'
search = [arg for path in dirs for arg in ('-L', f'dependency={path}')]
env = dict(os.environ, SEMIO_TEST_ARTIFACT_DIR=str(output.parent.resolve()), S_DATA_DIR=str((generated / 'native-unbound-test').resolve()))
built = subprocess.run([rustc, '--edition=2021', '--test', '-o', str(output), '-', *search, *externs], input=source, text=True, env=env)
if built.returncode: raise SystemExit(built.returncode)
subprocess.run([str(output.resolve())], env=env, check=True)
