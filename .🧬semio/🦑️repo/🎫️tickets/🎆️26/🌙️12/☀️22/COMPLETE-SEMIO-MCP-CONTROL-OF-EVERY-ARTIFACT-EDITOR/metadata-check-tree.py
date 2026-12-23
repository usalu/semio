#!/usr/bin/env python3
"""🧮️ metadata-check.py over every crate under CHECK_ROOTS (copy-relative folders, colon separated): checks them with `rustc --emit=metadata` against what earlier builds left, in
dependency order, without Cargo and without a build turn: python3 metadata-check.py [--tests] [crate…]"""
import glob, json, os, re, subprocess, sys

ROOT = '/Users/ueli/Documents/semio'
COPY = os.environ.get('CHECK_COPY', f'{ROOT}/.cache/native-mcp/src')
BUILD = f'{ROOT}/.cache/native-mcp/b/debug/build'
MODULES = f'{COPY}/🧰️framework/🛍️products/💻️os/🔨️modules'
OUT = os.environ.get('CHECK_OUT', f'{ROOT}/.cache/native-mcp/metadata-check')
RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')

def manifest_tables(path):
    tables, current = {}, {}
    for line in open(path, encoding='utf8'):
        header = re.match(r'\s*\[(.+)\]\s*$', line)
        if header:
            name = header.group(1)
            if name.startswith('target.') and name.endswith('dependencies') and ('not(' in name or 'unix' in name or 'macos' in name):
                name = 'dev-dependencies' if name.endswith('dev-dependencies') else 'dependencies'
            single = re.match(r'(dependencies|dev-dependencies)\.([A-Za-z0-9_-]+)$', name)
            if single:
                current = tables.setdefault(single.group(1), {}).setdefault(single.group(2), {})
            else:
                current = tables.setdefault(name, {})
            continue
        entry = re.match(r'\s*([A-Za-z0-9_-]+)(\.workspace)?\s*=\s*(.+)', line)
        if entry:
            key, _, value = entry.groups()
            text = re.match(r'"([^"]*)"', value)
            spec = text.group(1) if text else {}
            if not text:
                package = re.search(r'package\s*=\s*"([^"]*)"', value)
                if package:
                    spec['package'] = package.group(1)
                if re.search(r'optional\s*=\s*true', value):
                    spec['optional'] = True
            current[key] = spec
    return tables

members = open(f'{COPY}/Cargo.toml', encoding='utf8').read()
def table_text(path, header):
    text = open(path, encoding='utf8').read() if os.path.exists(path) else ''
    found = re.search(rf'^\[{re.escape(header)}\]\n(.*?)(?=^\[|\Z)', text, re.M | re.S)
    return dict(re.findall(r'^([A-Za-z0-9_]+)\s*=\s*"([^"]*)"', found.group(1), re.M)) if found else {}

EDITION = table_text(f'{COPY}/Cargo.toml', 'workspace.package').get('edition', '2021')
CONFIGURED = table_text(f'{COPY}/.cargo/config.toml', 'env') | {'SEMIO_BUILD_MODE': os.environ.get('SEMIO_BUILD_MODE', 'dev')}
crates = {}
ROOTS = [f'{COPY}/{root}' for root in os.environ['CHECK_ROOTS'].split(':')]
for manifest in [m for root in ROOTS for m in glob.glob(f'{root}/**/Cargo.toml', recursive=True)]:
    data = manifest_tables(manifest)
    if 'package' in data:
        crates[data['package']['name']] = (os.path.dirname(manifest), data)

def renamed(table):
    return {name.replace('-', '_'): (spec.get('package', name) if isinstance(spec, dict) else name) for name, spec in table.items()}

def artifact(directory, crate):
    for pattern in (f'lib{crate}-*.rmeta', f'lib{crate}-*.rlib', f'lib{crate}-*.dylib'):
        found = glob.glob(f'{directory}/out/{pattern}')
        if found:
            return found[0]

by_fingerprint, newest = {}, {}
# newest artifact by package name: a library may be named differently from its package
for unit in glob.glob(f'{BUILD}/*/*'):
    for record in glob.glob(f'{unit}/fingerprint/lib-*'):
        crate = os.path.basename(record)[4:]
        if crate.endswith('.json'):
            continue
        path = artifact(unit, crate)
        if path:
            by_fingerprint[open(record).read().strip()] = path
            stamp = os.path.getmtime(path)
            package = unit.split('/')[-2]
            if stamp > newest.get(package, (0, ''))[0]:
                newest[package] = (stamp, path)

def recorded(package, kind, crate):
    records = sorted(glob.glob(f'{BUILD}/{package}/*/fingerprint/{kind}-{crate}.json'), key=os.path.getmtime, reverse=True)
    if not records:
        return {}, []
    data = json.load(open(records[0]))
    externs = {}
    for _, name, _, fingerprint in data['deps']:
        path = by_fingerprint.get(fingerprint.to_bytes(8, 'little').hex())
        if path:
            externs[name] = path
    return externs, json.loads(data['features'])

order = []
def visit(name, trail=()):
    if name in order or name in trail:
        return
    directory, data = crates[name]
    for dependency in renamed(data.get('dependencies', {})).values():
        if dependency in crates:
            visit(dependency, trail + (name,))
    order.append(name)

tests = '--tests' in sys.argv
wanted = [argument for argument in sys.argv[1:] if not argument.startswith('--')] or sorted(crates)
for name in wanted:
    visit(name)
if tests:
    for name in list(order):
        for dependency in renamed(crates[name][1].get('dev-dependencies', {})).values():
            if dependency in crates:
                visit(dependency)

search = sorted({os.path.dirname(path) for path in glob.glob(f'{BUILD}/*/*/out/lib*.r*')} | {os.path.dirname(path) for path in glob.glob(f'{BUILD}/*/*/out/lib*.dylib')})
built, failed = {}, []

def compile_unit(name, test):
    directory, data = crates[name]
    crate = data.get('lib', {}).get('name', name.replace('-', '_'))
    source = os.path.normpath(os.path.join(directory, data.get('lib', {}).get('path', 'src/lib.rs')))
    externs, features = recorded(name, 'test-lib' if test else 'lib', crate)
    if not externs:
        externs, features = recorded(name, 'lib', crate)
    wanted_deps = renamed(data.get('dependencies', {}))
    if test:
        wanted_deps |= renamed(data.get('dev-dependencies', {}))
    declared = data.get('dependencies', {}) | (data.get('dev-dependencies', {}) if test else {})
    for key, package in wanted_deps.items():
        spec = declared.get(key.replace('_', '-'), declared.get(key))
        if package in crates:
            if package in built:
                externs[key] = built[package]
            continue
        fallback = newest.get(package)
        if fallback:
            library = os.path.basename(fallback[1])[3:].rsplit('-', 1)[0]
            externs.setdefault(key if isinstance(spec, dict) and 'package' in spec else library, fallback[1])
        elif key not in externs and not (isinstance(spec, dict) and spec.get('optional')):
            print(f'  no artifact of {package} for {name}')
    out = f'{OUT}/{name}{"-test" if test else ""}'
    os.makedirs(out, exist_ok=True)
    arguments = ['--crate-name', crate, '--edition', data.get('package', {}).get('edition') or EDITION, source, '--emit=metadata', '--out-dir', out, '--cap-lints', 'allow', '--error-format', 'short', '-C', f'metadata={name}{int(test)}', '-C', f'extra-filename=-{name}']
    arguments += ['--test'] if test else ['--crate-type', 'lib']
    for feature in features:
        arguments += ['--cfg', f'feature="{feature}"']
    for key, path in externs.items():
        arguments += ['--extern', f'{key}={path}']
    for path in [f'{OUT}/{done}' for done in built] + search:
        arguments += ['-L', f'dependency={path}']
    open(f'{out}/args', 'w').write('\n'.join(arguments))
    environment = os.environ | CONFIGURED | {'CARGO_MANIFEST_DIR': directory, 'CARGO_PKG_NAME': name, 'CARGO_PKG_VERSION': '0.1.0', 'CARGO_CRATE_NAME': crate, 'RUSTC_BOOTSTRAP': '1'}
    result = subprocess.run([RUSTC, f'@{out}/args'], capture_output=True, text=True, env=environment, cwd=COPY)
    errors = [line for line in result.stderr.splitlines() if 'error' in line]
    print(f'{"ok  " if result.returncode == 0 else "FAIL"} {name}{" (tests)" if test else ""}', flush=True)
    for line in errors[:14]:
        print('   ', re.sub(r'.*🔨️modules/', '', line)[:260])
    if result.returncode:
        failed.append(name)
    elif not test:
        built[name] = f'{out}/lib{crate}-{name}.rmeta'

for name in order:
    compile_unit(name, False)
if tests:
    for name in wanted:
        compile_unit(name, True)
print(len(failed), 'failed:', ' '.join(failed))
