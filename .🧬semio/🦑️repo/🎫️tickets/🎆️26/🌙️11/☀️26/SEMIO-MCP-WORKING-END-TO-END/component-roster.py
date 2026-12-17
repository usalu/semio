#!/usr/bin/env python3
"""🧭 Resolve component identities and emit a build-free roster."""
import argparse
import hashlib
import json
from pathlib import Path
import sys
import subprocess

ROOT = Path(__file__).resolve().parents[7]
TICKET = Path(__file__).resolve().parent
CATALOG = ROOT / '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'
TARGET = TICKET / '🗑️generated/coverage-wasm-target'
FALLBACK_ENV = {
    'CARGO_BUILD_RUSTC': 'rustc',
    'CARGO_BUILD_RUSTC_WRAPPER': '',
    'RUSTC_WRAPPER': '',
    'CARGO_BUILD_BUILD_DIR': str(TARGET / 'b'),
    'CARGO_INCREMENTAL': '0',
    'CARGO_PROFILE_DEV_DEBUG': '0',
    'CARGO_PROFILE_DEV_OPT_LEVEL': 's',
    'CARGO_PROFILE_DEV_CODEGEN_UNITS': '16',
    'CARGO_PROFILE_DEV_LTO': 'off',
    'RUSTFLAGS': '-Z threads=1 -Z share-generics=yes -C link-arg=--max-memory=536870912 -C link-arg=-zstack-size=8388608 -C link-arg=--threads=1 -C strip=symbols',
}


def model_state(plugin, crate):
    env = TICKET / '🗑️generated' / f'tested-model-{plugin}.json'
    if not env.is_file():
        return 'missing'
    try:
        data = json.loads(env.read_text(encoding='utf-8'))
        manifest = json.loads(data['SEMIO_MCP_COMPONENT_MODELS'])
        model, = manifest['models']
        root = Path(model['root'])
        component = root / '📦️component.wasm'
        actor = root / '📦️actor.semio'
        descriptor = json.loads((root / '🔣️.json').read_text(encoding='utf-8'))
        if (model['pluginId'] != plugin or model['cratePath'] != crate or
                descriptor['manifest']['pluginId'] != plugin):
            return 'invalid'
        with component.open('rb') as stream:
            header = stream.read(8)
            if header != b'\x00asm\x0d\x00\x01\x00':
                return 'invalid'
            preparation = model.get('preparedActor')
            if preparation is None:
                return 'raw'
            digest = hashlib.sha256(header)
            for block in iter(lambda: stream.read(1024 * 1024), b''):
                digest.update(block)
        with actor.open('rb') as stream:
            actor_header = stream.read(57)
            if len(actor_header) != 57 or actor_header[:9] != b'SEMIOPA\0\x01' or actor_header[9:41] != digest.digest():
                return 'invalid'
            actor_digest = hashlib.sha256(actor_header)
            for block in iter(lambda: stream.read(1024 * 1024), b''):
                actor_digest.update(block)
        if actor_digest.hexdigest() != preparation['imageSha256'] or actor.stat().st_size != preparation['imageBytes']:
            return 'invalid'
        return 'prepared'
    except (OSError, KeyError, ValueError, TypeError):
        return 'invalid'


def parse_toml(path):
    code = "const fs=require('fs');const t=require('smol-toml');process.stdout.write(JSON.stringify(t.parse(fs.readFileSync(process.argv[1],'utf8'))))"
    return json.loads(subprocess.check_output(['node', '-e', code, str(path)], cwd=ROOT, text=True))


def roster():
    registry = json.loads((CATALOG / '🦀️catalog.json').read_text(encoding='utf-8'))['plugins']
    sources = json.loads((CATALOG / '🗂️sources.json').read_text(encoding='utf-8'))
    index = {x['pluginId']: x for x in sources}
    if len(index) != len(sources) or len(registry) != len(index) or len({x['pluginId'] for x in registry}) != len(registry):
        raise ValueError('registry identity count or uniqueness mismatch')
    rows = []
    for entry in registry:
        plugin, crate, output = (entry[k] for k in ('pluginId', 'cratePath', 'wasmOut'))
        source = index[plugin]
        if any(source[k] != entry[k] for k in ('cratePath', 'wasmOut', 'role')):
            raise ValueError(f'{plugin}: registry/source identity mismatch')
        manifest_path = ROOT / crate / 'Cargo.toml'
        data = parse_toml(manifest_path)
        package = data['package']
        name = package['name']
        lib = data.get('lib', {}).get('name', name.replace('-', '_'))
        if (source['packageName'] != name or source['packageId'] != package['metadata']['component']['package'] or output != lib + '.wasm'):
            raise ValueError(f'{plugin}: manifest identity mismatch')
        workspace = (manifest_path.parent / package.get('workspace', '.')).resolve()
        workspace_manifest = workspace / 'Cargo.toml'
        if 'workspace' not in parse_toml(workspace_manifest):
            raise ValueError(f'{plugin}: workspace missing')
        rows.append({'pluginId': plugin, 'cratePath': crate, 'package': name,
                     'workspace': str(workspace_manifest.relative_to(ROOT)), 'wasmOut': output,
                     'managed': ['repo', 'run', f'{name}:component:prototype', '--language=en'],
                     'fallback': ['cargo', 'rustc', '--offline', '--config', 'profile.dev.package.semio-os-inference.opt-level=0',
                                  '--manifest-path', str(workspace_manifest), '-p', name, '--lib', '--target', 'wasm32-wasip2',
                                  '-j', '1', '--target-dir', str(TARGET), '--', '-Zno-parallel-backend'],
                     'fallbackEnv': FALLBACK_ENV,
                     'managedStatus': 'candidate; graph admission prevented target verification',
                     'warmTarget': str(TARGET), 'modelState': model_state(plugin, crate)})
    return rows


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--plugin', help='select one exact plugin ID')
    args = parser.parse_args()
    rows = roster()
    selected = [r for r in rows if not args.plugin or r['pluginId'] == args.plugin]
    if not selected:
        parser.error('unknown plugin ID')
    print(json.dumps({'registryCount': len(rows),
                      'rawModelCount': sum(row['modelState'] == 'raw' for row in rows),
                      'preparedModelCount': sum(row['modelState'] == 'prepared' for row in rows),
                      'models': selected}, ensure_ascii=False, indent=2))


if __name__ == '__main__':
    try:
        main()
    except (OSError, ValueError, KeyError) as error:
        print(f'component-roster: {error}', file=sys.stderr)
        sys.exit(1)
