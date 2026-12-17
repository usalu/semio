#!/usr/bin/env python3
"""🧭 Type-check the retained MCP dependency graph using exact native metadata identities."""
import argparse
import json
import os
from pathlib import Path
import re
import subprocess

ROOT = Path(__file__).resolve().parents[7]
GENERATED = Path(__file__).parent / '🗑️generated'
BUILD = GENERATED / 'coverage-native-target/b/debug/build'


def main():
    """🔬 Recheck only crates downstream of wire, sequentially and without code generation."""
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('--through', default='semio-os-mcp-http-transport')
    parser.add_argument('--seed', choices=('e8db66f157fcdb0b', 'e7c729f6cadde067', '76d88b979faa736f'), default='e8db66f157fcdb0b')
    args = parser.parse_args()
    fingerprints = {int.from_bytes(bytes.fromhex(path.read_text().strip()), 'little'): path
                    for path in BUILD.glob('*/*/fingerprint/lib-*') if not path.suffix and path.stat().st_size == 16}
    seed_signature = BUILD / 'semio-os-mcp-http-transport' / args.seed / 'fingerprint/lib-semio_os_mcp_http_transport'
    chosen = {}
    def artifact(signature):
        """📦 Select an artifact for one exact retained compiler identity."""
        name = signature.name.removeprefix('lib-')
        suffix = signature.parent.parent.name
        out = signature.parent.parent / 'out'
        for extension in ('.rmeta', '.dylib', '.so', '.dll', '.rlib'):
            path = out / f'lib{name}-{suffix}{extension}'
            if path.is_file():
                return path
        raise ValueError(f'No exact artifact for {name}-{suffix}')
    def visit(signature):
        """🌳 Topologically select each crate that transitively depends on wire."""
        if signature in chosen:
            return chosen[signature][0]
        metadata = json.loads(signature.with_suffix('.json').read_bytes())
        selected = signature.name == 'lib-semio_os_mcp_wire'
        deps = []
        for _, name, _, fingerprint in metadata['deps']:
            if name == 'build_script_build':
                continue
            if fingerprint not in fingerprints:
                raise ValueError(f'Missing fingerprint for {signature}: {name} {fingerprint:x}')
            child = fingerprints[fingerprint]
            deps.append((name, child))
            if visit(child):
                selected = True
        chosen[signature] = (selected, metadata, deps)
        return selected
    visit(seed_signature)
    selected = [signature for signature, (affected, _, _) in chosen.items() if affected]
    seed = artifact(seed_signature)
    listing = subprocess.check_output(['rustc', '-Z', 'ls=root', str(seed)], text=True)
    identities = set(re.findall(r'^\d+ (\w+)-([0-9a-f]{16}) hash ', listing, re.MULTILINE))
    directories = {artifact(signature).parent for signature in chosen
                   if (signature.name.removeprefix('lib-'), signature.parent.parent.name) in identities}
    manifests = {}
    for name in subprocess.check_output(['rg', '--files', '🧰️framework/🛍️products/💻️os/🔨️modules/🌉️mcp', '-g', 'Cargo.toml'], cwd=ROOT, text=True).splitlines():
        manifest = ROOT / name
        text = manifest.read_text(encoding='utf-8')
        package = re.search(r'^name\s*=\s*"([^"]+)"', text, re.MULTILINE)
        lib = re.search(r'^\[lib\]\s*\n(.*?)(?=^\[|\Z)', text, re.MULTILINE | re.DOTALL)
        if package and lib:
            path = re.search(r'^path\s*=\s*"([^"]+)"', lib.group(1), re.MULTILINE)
            if path:
                manifests[package.group(1)] = (manifest, (manifest.parent / path.group(1)).resolve(), text)
    output = GENERATED / 'native-mcp-overlay'
    output.mkdir(parents=True, exist_ok=True)
    outputs = {}
    for signature in selected:
        package = signature.parent.parent.parent.name
        if package not in manifests:
            raise ValueError(f'No source manifest for {package}')
        manifest, source, text = manifests[package]
        crate = signature.name.removeprefix('lib-')
        _, metadata, deps = chosen[signature]
        destination = output / f'lib{crate}.rmeta'
        flags = [str(source), '--crate-name', crate, '--crate-type', 'lib', '--edition', '2021', '--emit', 'metadata', '-Zthreads=1', '-C', f'metadata=mcp_overlay_{crate}', '-o', str(destination)]
        for feature in json.loads(metadata['features']):
            flags.extend(('--cfg', f'feature="{feature}"'))
        for directory in sorted(directories | {output}):
            flags.extend(('-L', f'dependency={directory}'))
        for alias, child in deps:
            flags.extend(('--extern', f'{alias}={outputs.get(child) or artifact(child)}'))
        invocation = output / f'{crate}.args'
        invocation.write_text('\n'.join(flags) + '\n', encoding='utf-8')
        match = re.search(r'^version\s*=\s*"([^"]+)"', text, re.MULTILINE)
        env = dict(os.environ, CARGO_MANIFEST_DIR=str(manifest.parent), CARGO_PKG_NAME=package, CARGO_PKG_VERSION=match.group(1) if match else '0.1.0')
        print(f'Checking {package} against retained {signature.parent.parent.name}', flush=True)
        result = subprocess.run(['rustc', f'@{invocation}'], cwd=ROOT, env=env, check=False)
        if result.returncode:
            return result.returncode
        outputs[signature] = destination
        if package == args.through:
            return 0
    raise ValueError(f'{args.through} is not in the selected graph')


if __name__ == '__main__':
    raise SystemExit(main())
