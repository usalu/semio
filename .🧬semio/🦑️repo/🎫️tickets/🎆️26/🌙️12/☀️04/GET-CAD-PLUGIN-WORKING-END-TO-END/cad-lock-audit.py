"""🔎 Compare local manifest dependency declarations with CAD lock package edges."""
import pathlib
import subprocess
import tomllib

root = pathlib.Path.cwd()
lock = tomllib.loads((root / '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock').read_text())
packages = {p['name']: p for p in lock['package'] if 'source' not in p}
paths = subprocess.check_output(['rg', '--files', '-g', 'Cargo.toml'], text=True).splitlines()
for path in paths:
    try:
        manifest = tomllib.loads((root / path).read_text())
    except (OSError, tomllib.TOMLDecodeError):
        continue
    if (root / path).stat().st_mtime <= (root / '✏️s/🔌️plugins/📐️cad/🗿️artifacts/📐️cad/Cargo.lock').stat().st_mtime:
        continue
    name = manifest.get('package', {}).get('name')
    if name not in packages:
        continue
    dependencies = set()
    groups = [manifest] + list(manifest.get('target', {}).values())
    for group in groups:
        for kind in ('dependencies', 'build-dependencies'):
            for key, value in group.get(kind, {}).items():
                if isinstance(value, dict) and value.get('optional'):
                    continue
                dependencies.add(value.get('package', key) if isinstance(value, dict) else key)
    actual = {value.split(' ')[0] for value in packages[name].get('dependencies', [])}
    missing = sorted(dependencies - actual)
    if missing:
        print(path, name, ','.join(missing))
