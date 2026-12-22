from pathlib import Path
import json
import subprocess
import sys
ticket=Path(__file__).resolve().parent
root=next(parent for parent in ticket.parents if (parent/'Cargo.toml').exists())
out=ticket/'🗑️generated'
scene=root/'🧰️framework/🔨️modules/🖱️ui/🎬️scene'
paths={
    'VIEWS_SOURCE': scene/'🎬️scenes/📄️views/🦀️.rs',
    'NEUTRAL_FIXTURE': scene/'🧪️tests/🧫️fixtures/🚚️icon-render-lanes/🔣️.json',
}
harness=out/'icon-scene-native-lanes.rs'
source=(ticket/'icon-scene-native-lanes.rs.in').read_text()
for marker,path in paths.items():
    source=source.replace(marker,json.dumps(str(path),ensure_ascii=False))
reconcile = root/'🧰️framework/🔨️modules/🖱️ui/🌳️retained/🌳️tree/🔀️reconcile/🖼️surface-scene-and-row-nodes/🦀️.rs'
production = reconcile.read_text()
start = production.index('pub fn handoff_verified_icon_request_digest')
end = production.index('\n// #region reconcile', start)
harness.write_text(source.replace('VERIFIED_HANDOFF', production[start:end]))
cache=root/'.cache/b/r/m/u/l/qda194f/prototype/build'
links=[f'-Ldependency={path}' for path in cache.glob('*/*/out')]
packages={
    'protocol': ('semio-framework-replication','6a160016efde032f'),
    'serde': ('serde','4558227e332c5bb6'),
    'serde_json': ('serde_json','fa07930f4a5b4cc5'),
    'semio_framework_pack_json': ('semio-framework-pack-json','70a9e9c454e6e902'),
    'semio_framework_pack_json_source_sink': ('semio-framework-pack-json-source-sink','2f453a64ee1cbc05'),
    'semio_framework_value': ('semio-framework-value','678c2f79aca48d95'),
    'semio_ui_scene_doc': ('semio-ui-scene-doc','9e6904d8f3332616'),
    'semio_ui_scene_pack': ('semio-ui-scene-pack','b69f54a8df8c3406'),
}
for alias,(package,unit) in packages.items():
    for suffix in ['rmeta','rlib']:
        path=next((cache/package).glob(f'*/out/lib{alias}-{unit}.{suffix}'))
        links.append(f'--extern={alias}={path}')
binary=out/'icon-scene-native-lanes-tests'
rustc=Path.home()/'.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc'
for cmd in [[rustc,'--edition=2021','-Aunused','--test',harness,*links,'-o',binary],[binary,'--test-threads=1']]:
    result=subprocess.run(cmd,cwd=root)
    if result.returncode:
        sys.exit(result.returncode)

views = out/'libsemio_ui_scene_views_current.rlib'
result = subprocess.run([rustc,'--edition=2021','--crate-name=semio_ui_scene_views','--crate-type=rlib',paths['VIEWS_SOURCE'],*links,'-o',views],cwd=root)
if result.returncode:
    sys.exit(result.returncode)
facade = scene/'📦️packages/🦀️rust/🦀️.rs'
receipt = next((cache/'semio-ui-scene').glob('*/out/*.semio-deps'))
dependencies = json.loads(receipt.read_text())['dependencies']
facade_links = [f'-Ldependency={path}' for path in cache.glob('*/*/out')]
for filename, _ in dependencies:
    alias = filename.rsplit('-', 1)[0]
    if alias == 'semio_ui_scene_views':
        continue
    if not alias.startswith('semio_ui_scene_') and alias != 'serde_json':
        continue
    package = alias.replace('_','-') if alias != 'serde_json' else alias
    for suffix in ['rmeta','rlib']:
        path=next((cache/package).glob(f'*/out/lib{filename}.{suffix}'))
        facade_links.append(f'--extern={alias}={path}')
facade_links.append(f'--extern=semio_ui_scene_views={views}')
binary = out/'icon-scene-native-catalog-tests'
for cmd in [[rustc,'--edition=2021','--crate-name=semio_ui_scene','--test',facade,*facade_links,'-o',binary],[binary,'--test-threads=1']]:
    result=subprocess.run(cmd,cwd=root)
    if result.returncode:
        sys.exit(result.returncode)
