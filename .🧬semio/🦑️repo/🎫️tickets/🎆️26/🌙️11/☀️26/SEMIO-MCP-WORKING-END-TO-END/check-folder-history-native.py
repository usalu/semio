"""🔬 Check the folder history owner against the exact retained native graph."""
import json, os, runpy, shutil, subprocess, sys
from pathlib import Path

here = Path(__file__).parent
build = here / '🗑️generated/coverage-native-target/b/debug/build'
index = {}
for path in build.glob('*/*/fingerprint/lib-*'):
    if path.suffix or path.stat().st_size != 16:
        continue
    try:
        index[int.from_bytes(bytes.fromhex(path.read_text().strip()), 'little')] = path
    except (ValueError, OSError):
        continue

root = build / 'semio-os-mcp-plugin-runtime/9144594eec633c42/fingerprint/lib-semio_os_mcp_plugin_runtime'
seen, names, todo = set(), {}, [root]
while todo:
    current = todo.pop()
    if current in seen:
        continue
    seen.add(current)
    for _, name, _, fingerprint in json.loads(current.with_suffix('.json').read_text())['deps']:
        if fingerprint in index:
            names.setdefault(name, index[fingerprint])
            todo.append(index[fingerprint])

def artifact(signature):
    crate = signature.name.removeprefix('lib-')
    for suffix in ('.rmeta', '.dylib', '.so', '.dll', '.rlib'):
        found = list((signature.parent.parent / 'out').glob(f'*{crate}-*{suffix}'))
        if found:
            assert len(found) == 1, found
            return found[0]
    raise ValueError(signature)

def child(parent, name):
    return next(index[fingerprint] for _, dep, _, fingerprint in json.loads(parent.with_suffix('.json').read_text())['deps'] if dep == name)

kernel = child(root, 'semio_os_kernel')
sync = child(kernel, 'semio_os_store_sync_native')
history = names['semio_os_history']
extra = {name: artifact(names[name]) for name in ('semio_framework_job_native_decode', 'semio_framework_value_native_owned', 'semio_os_history', 'semio_plugin_document_media')}
extra['semio_framework_replication'] = artifact(child(history, 'protocol'))
generated = here / '🗑️generated'
document = build / 'semio-os-store-document/a02bb55f49d3f227/fingerprint/lib-semio_os_store_document'
extra['semio_framework_dsl_record'] = artifact(child(document, 'semio_framework_dsl_record'))
isolated = generated / 'folder-history-metadata'
isolated.mkdir(exist_ok=True)
document_artifact = isolated / 'libsemio_os_store_document.rmeta'
shutil.copyfile(generated / 'native-check-semio_os_store_document.rmeta', document_artifact)
extra['semio_os_store_document'] = document_artifact
document_seen, document_todo = set(), [document]
while document_todo:
    current = document_todo.pop()
    if current in document_seen:
        continue
    document_seen.add(current)
    for _, _, _, fingerprint in json.loads(current.with_suffix('.json').read_text())['deps']:
        if fingerprint in index:
            document_todo.append(index[fingerprint])
document_dirs = {path.parent.parent / 'out' for path in document_seen}
real_run = subprocess.run

def check(package, source, manifest, signature, overrides):
    def invoke(args, **kwargs):
        if args[0] == 'rustc':
            args = list(args)
            output = args.index('-o') + 1
            args[output] = str(isolated / f'lib{signature.name.removeprefix("lib-")}.rmeta')
            for directory in sorted(document_dirs):
                args += ['-L', f'dependency={directory}']
            for name, path in overrides.items():
                for position in range(len(args) - 1):
                    if args[position] == '--extern' and args[position + 1].startswith(name + '='):
                        args[position + 1] = f'{name}={path}'
                        break
                else:
                    args += ['--extern', f'{name}={path}']
                args += ['-L', f'dependency={Path(path).parent}']
        return real_run(args, **kwargs)
    subprocess.run = invoke
    sys.argv = ['check-cached-native.py', package, source, manifest, '--snapshot', signature.parent.parent.name]
    try:
        runpy.run_path(str(here / 'check-cached-native.py'), run_name='__main__')
    except SystemExit as error:
        if error.code:
            raise

base = '🧰️framework/🛍️products/💻️os'
sync_base = base + '/🔨️modules/🏪️store/🔄️sync/🖥️native'
if os.environ.get('FOLDER_CHECK_FROM_KERNEL') != '1' and os.environ.get('FOLDER_CHECK_RUNTIME_ONLY') != '1':
    check('semio-os-store-sync-native', sync_base + '/🦀️.rs', sync_base + '/📦️packages/🦀️rust/Cargo.toml', sync, {})
if os.environ.get('FOLDER_CHECK_SYNC_ONLY') == '1':
    sys.exit(0)
if os.environ.get('FOLDER_CHECK_RUNTIME_ONLY') != '1':
    check('semio-os-kernel', base + '/📦️packages/🦀️rust/🦀️.rs', base + '/📦️packages/🦀️rust/Cargo.toml', kernel,
          {'semio_os_store_sync_native': isolated / 'libsemio_os_store_sync_native.rmeta'})
if os.environ.get('FOLDER_CHECK_KERNEL_ONLY') == '1':
    sys.exit(0)
runtime = base + '/🔨️modules/🌉️mcp/⚙️plugin-runtime'
check('semio-os-mcp-plugin-runtime', runtime + '/🦀️.rs', runtime + '/📦️packages/🦀️rust/Cargo.toml', root,
      {**extra, 'semio_os_kernel': isolated / 'libsemio_os_kernel.rmeta'})
