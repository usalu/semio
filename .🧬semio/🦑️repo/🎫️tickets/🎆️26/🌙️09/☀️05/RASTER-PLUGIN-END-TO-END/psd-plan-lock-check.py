import tomllib
from pathlib import Path

root = Path('✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/🥞️psd')
main = root / '📦️packages/🦀️rust/Cargo.toml'
manifest = tomllib.loads(main.read_text())
compression_path = (main.parent / manifest['dependencies']['semio-s-artifact-stdio-psd-compression']['path']).resolve()
compression = tomllib.loads((compression_path / 'Cargo.toml').read_text())
assert compression['package']['name'] == 'semio-s-artifact-stdio-psd-compression'
plan = root / '🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/📥️decode/🧭️admission/🌳️document/📦️packages/🦀️rust/Cargo.toml'
plan_manifest = tomllib.loads(plan.read_text())
assert (plan.parent / plan_manifest['dependencies']['semio-s-artifact-stdio-psd']['path']).resolve() == main.parent.resolve()
pixels = plan.parent.parent.parent / '🖼️pixels/📦️packages/🦀️rust/Cargo.toml'
pixels_manifest = tomllib.loads(pixels.read_text())
assert (pixels.parent / pixels_manifest['dependencies']['semio-s-artifact-stdio-psd-document-plan']['path']).resolve() == plan.parent.resolve()
workspace = tomllib.loads((root / 'Cargo.toml').read_text())['workspace']
assert str(compression_path.relative_to(root.resolve())) in workspace['members']
assert str(plan.parent.relative_to(root)) in workspace['members']
assert str(pixels.parent.relative_to(root)) in workspace['members']
paths = [root / 'Cargo.lock', Path('🌎️hub/Cargo.lock'), Path('✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/Cargo.lock')]
for path in paths:
    packages = {p['name']: p for p in tomllib.loads(path.read_text())['package'] if p['name'].startswith('semio-s-artifact-stdio-psd')}
    assert 'semio-s-artifact-stdio-psd-compression' in packages
    assert 'semio-s-artifact-stdio-psd-compression' in packages['semio-s-artifact-stdio-psd']['dependencies']
    if True:
        assert set(packages['semio-s-artifact-stdio-psd-document-plan']['dependencies']) == {'semio-framework-value', 'semio-s-artifact-stdio-psd'}
        assert set(packages['semio-s-artifact-stdio-psd-document-pixels']['dependencies']) == {'semio-framework-deflate', 'semio-framework-value', 'semio-s-artifact-stdio-psd', 'semio-s-artifact-stdio-psd-compression', 'semio-s-artifact-stdio-psd-document-plan'}
    if path != paths[0]:
        all_packages = {p['name']: p for p in tomllib.loads(path.read_text())['package']}
        deps = all_packages['semio-s-artifact-raster-raster-io-formats']['dependencies']
        assert 'semio-s-artifact-stdio-psd-document-plan' in deps
        assert 'semio-s-artifact-stdio-psd-document-pixels' in deps
    print(path, 'local PSD edges valid')

formats = Path('✏️s/🔌️plugins/🖨️raster/🗿️artifacts/🖨️raster/🏅️standards/🔖️1/🪆️subsets/✳️any/🚪️io/🏭️format-bridges/📦️packages/🦀️rust/Cargo.toml')
formats_dependencies = tomllib.loads(formats.read_text())['dependencies']
assert (formats.parent / formats_dependencies['semio-s-artifact-stdio-psd-document-plan']['path']).resolve() == plan.parent.resolve()
assert (formats.parent / formats_dependencies['semio-s-artifact-stdio-psd-document-pixels']['path']).resolve() == pixels.parent.resolve()
print('Raster format bridge paths resolve to PSD plan and pixels')
