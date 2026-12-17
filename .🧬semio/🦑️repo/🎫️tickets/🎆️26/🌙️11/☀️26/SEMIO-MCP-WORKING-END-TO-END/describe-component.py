#!/usr/bin/env python3
"""🔎 Emit an isolated descriptor and check its prepared actor identity."""
import argparse
import hashlib
import json
from pathlib import Path
import re
import shutil
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[7]
TICKET = Path(__file__).resolve().parent
BINARY = ROOT / '.cache/b/r/m/published/e4430800dcc49d7ed863/prototype/semio-plugin-describe'
OUTPUT = TICKET / '🗑️generated' / 'described'
CATALOG = ROOT / '✏️s/🧑‍💻dev/🧩️catalog/🤖️generated'


def sha256_file(path):
    digest = hashlib.sha256()
    with path.open('rb') as stream:
        for chunk in iter(lambda: stream.read(1024 * 1024), b''):
            digest.update(chunk)
    return digest.digest()


def check_output_paths(paths):
    """📏 Apply the full native path limit before creating generated artifacts."""
    for path in paths:
        if len(str(path.resolve()).encode('utf-16-le')) // 2 > 256:
            raise ValueError(f'Test output path exceeds 256 UTF-16 code units: {path}')


def stage_model(component, descriptor, actor, plugin, digest, environment):
    registry = json.loads((CATALOG / '🦀️catalog.json').read_text(encoding='utf-8'))
    crate, = [entry['cratePath'] for entry in registry['plugins'] if entry['pluginId'] == plugin]
    crate_key = hashlib.sha256(crate.encode()).hexdigest()[:24]
    generation = hashlib.sha256(digest + sha256_file(descriptor)).hexdigest()[:24]
    root = OUTPUT.parent / 'browser' / 'prototype' / 'component-models' / crate_key / generation
    sources = {'📦️component.wasm': component, '🔣️.json': descriptor}
    if actor is not None:
        sources['📦️actor.semio'] = actor
    destinations = [root / name for name in sources]
    check_output_paths([environment, *destinations, *(path.with_suffix('.pending') for path in destinations)])
    root.mkdir(parents=True, exist_ok=True)
    checksums = {}
    for name, source in sources.items():
        checksum = sha256_file(source)
        destination = root / name
        if not destination.exists():
            pending = destination.with_suffix('.pending')
            shutil.copyfile(source, pending)
            pending.replace(destination)
        if sha256_file(destination) != checksum:
            raise ValueError(f'Test model bytes changed: {destination}')
        checksums[name] = checksum
    model = {'pluginId': plugin, 'cratePath': crate, 'root': str(root)}
    if actor is not None:
        model['preparedActor'] = {'imageSha256': checksums['📦️actor.semio'].hex(), 'imageBytes': actor.stat().st_size}
    manifest = json.dumps({'version': 1, 'mode': 'prototype', 'models': [model]}, ensure_ascii=False)
    environment.write_text(json.dumps({'SEMIO_PLUGIN_CATALOG': str(CATALOG), 'SEMIO_MCP_COMPONENT_MODELS': manifest}), encoding='utf-8')
    print(f'prepared a ticket-local native test model: {environment}')


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('component', type=Path)
    parser.add_argument('name')
    parser.add_argument('--describer', type=Path, default=BINARY)
    parser.add_argument('--stage-model', action='store_true')
    parser.add_argument('--model-environment', type=Path)
    parser.add_argument('--output-directory', type=Path)
    parser.add_argument('--require-prepared-actor', action='store_true')
    args = parser.parse_args()
    if re.fullmatch(r'[a-z][a-z0-9-]{0,63}', args.name) is None:
        parser.error('name must be a plugin ID')
    environment = OUTPUT.parent / f'tested-model-{args.name}.json'
    if args.model_environment is not None:
        environment = args.model_environment.resolve()
        if not args.stage_model or not environment.is_relative_to(OUTPUT.parent.resolve()) or environment.suffix != '.json':
            parser.error('model environment requires staging and a JSON path inside ticket-generated output')
    describer = args.describer.resolve(strict=True)
    component = args.component.resolve(strict=True)
    digest = sha256_file(component)
    out = (args.output_directory or OUTPUT / args.name).resolve()
    if not out.is_relative_to(OUTPUT.parent.resolve()):
        parser.error('descriptor output must be inside ticket-generated output')
    check_output_paths(out / name for name in ('🛂️.descriptor.semio', '🔣️.json', '📦️actor.semio'))
    out.mkdir(parents=True, exist_ok=False)
    result = subprocess.run([str(describer), 'describe', str(component), '--out', str(out), '--prepare-actor'], check=False)
    if result.returncode:
        return result.returncode
    pack = out / '🛂️.descriptor.semio'
    descriptor = out / '🔣️.json'
    actor = out / '📦️actor.semio'
    if not pack.is_file() or not pack.stat().st_size:
        raise ValueError('descriptor pack missing or empty')
    parsed = json.loads(descriptor.read_text(encoding='utf-8'))
    if not isinstance(parsed, dict) or not parsed:
        raise ValueError('descriptor JSON must be a nonempty object')
    if parsed.get('manifest', {}).get('pluginId') != args.name:
        raise ValueError('descriptor belongs to a different plugin')
    if actor.is_file():
        with actor.open('rb') as image:
            if image.read(9) != b'SEMIOPA\0\x01' or image.read(32) != digest:
                raise ValueError('actor image header or component digest mismatch')
            if len(image.read(8)) != 8 or actor.stat().st_size < 57:
                raise ValueError('actor image is truncated')
    elif args.require_prepared_actor:
        raise ValueError(f'{args.name} did not emit a prepared actor image')
    else:
        actor = None
    print(f'validated descriptor pair: {out}; component sha256={digest.hex()}; prepared actor={actor is not None}')
    if args.stage_model:
        stage_model(component, descriptor, actor, args.name, digest, environment)
    return 0


if __name__ == '__main__':
    try:
        sys.exit(main())
    except (OSError, ValueError) as error:
        print(f'describe-component: {error}', file=sys.stderr)
        sys.exit(1)
