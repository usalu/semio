import argparse
import hashlib
import json
import os
from pathlib import Path


def sha(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        for chunk in iter(lambda: f.read(1024 * 1024), b''):
            h.update(chunk)
    return h.hexdigest()


def first_rule(text):
    text = text.replace('\\\r\n', ' ').replace('\\\n', ' ')
    escaped = False
    colon = None
    for i, c in enumerate(text):
        if c == '\n':
            break
        if c == ':' and not escaped and (i + 1 == len(text) or text[i + 1].isspace()):
            colon = i
            break
        escaped = c == '\\' and not escaped
    if colon is None:
        raise ValueError('missing first rule separator')
    def words(value):
        tokens, token = [], []
        escaped = False
        for c in value:
            if escaped:
                if not (c.isspace() or c in '\\#:'):
                    token.append('\\')
                token.append(c)
                escaped = False
            elif c == '\\':
                escaped = True
            elif c == '\n':
                break
            elif c.isspace():
                if token:
                    tokens.append(''.join(token))
                    token = []
            else:
                token.append(c)
        if escaped:
            raise ValueError('incomplete escape')
        if token:
            tokens.append(''.join(token))
        return tokens
    targets, tokens = words(text[:colon]), words(text[colon + 1:])
    if not tokens or not targets:
        raise ValueError('first rule has no dependencies')
    return targets, tokens


def inside(path, root):
    try:
        return path.relative_to(root)
    except ValueError:
        return None


def prove(args):
    receipt = json.loads(args.receipt.read_text())
    manifest = json.loads(args.manifest.read_text())
    marker = args.marker.read_text().strip()
    root = args.snapshot.resolve(strict=True)
    live = args.live.resolve(strict=True)
    roots = [(label, path.resolve(strict=True)) for label, paths in [('generated', args.generated), ('toolchain', args.toolchain)] for path in paths]
    errors, authored, excluded, aliases = [], [], [], []
    targets, dependencies = first_rule(args.depfile.read_text())
    target_paths = [Path(os.path.abspath(os.path.join(args.cwd, target))) for target in targets]
    if len(target_paths) != 1 or target_paths[0] != args.artifact.absolute():
        errors.append('first rule target does not name the artifact')
    if args.marker.absolute() != Path(str(args.artifact.absolute()) + '.build-start'):
        errors.append('marker does not belong to artifact')
    if manifest.get('version') != 1 or manifest.get('open') is not False:
        errors.append('manifest is not a closed version 1 manifest')
    entries = manifest.get('entries', {})
    if receipt.get('consistent') is not True or receipt.get('files') != len(entries):
        errors.append('receipt is inconsistent or manifest count differs')
    if receipt.get('digest') != marker or Path(receipt.get('snapshotRoot', '')).resolve() != root:
        errors.append('marker or snapshot root does not match receipt')
    seen = {}
    for name in dependencies:
        original = args.cwd / name
        lexical = Path(os.path.abspath(original))
        rel = inside(lexical, root)
        try:
            physical = original.resolve(strict=True)
        except OSError as e:
            errors.append(f'missing dependency {lexical}: {e}')
            continue
        if lexical in seen:
            if seen[lexical] != physical:
                errors.append(f'normalized dependency has conflicting physical paths: {lexical}')
            continue
        seen[lexical] = physical
        if physical != lexical.resolve(strict=False):
            errors.append(f'dependency changes identity when normalized: {original} -> {physical}')
            continue
        match = next(((label, base) for label, base in roots if inside(physical, base) is not None), None)
        if rel is not None and inside(physical, root) is not None:
            key = rel.as_posix()
            if key == '.cargo/config.toml' and key not in entries:
                excluded.append({'path': str(lexical), 'reason': 'snapshot-generated Cargo configuration absent from manifest'})
                continue
            expected = entries.get(key)
            if not isinstance(expected, list) or len(expected) < 2:
                errors.append(f'authored dependency absent from manifest: {key}')
                continue
            actual = sha(physical)
            authored.append({'path': key, 'sha256': actual})
            if actual != expected[1]:
                errors.append(f'authored dependency differs from manifest: {key}')
        elif rel is not None and inside(physical, live) is not None:
            aliases.append({'path': str(lexical), 'physical': str(physical)})
            errors.append(f'snapshot dependency aliases live checkout: {lexical} -> {physical}')
        elif match:
            excluded.append({'path': str(lexical), 'physical': str(physical), 'reason': match[0]})
        else:
            errors.append(f'dependency outside approved roots: {lexical} -> {physical}')
    return {'version': 1, 'ok': not errors, 'artifact': str(args.artifact.resolve()), 'artifactSha256': sha(args.artifact), 'depfile': str(args.depfile.resolve()), 'depfileSha256': sha(args.depfile), 'manifestSha256': sha(args.manifest), 'receiptMarker': marker, 'receiptFiles': receipt.get('files'), 'rawDependencyCount': len(set(dependencies)), 'dependencyCount': len(seen), 'authoredCount': len(authored), 'authored': authored, 'excluded': excluded, 'liveAliases': aliases, 'errors': errors}


def main():
    p = argparse.ArgumentParser()
    for name in ('artifact', 'depfile', 'manifest', 'receipt', 'marker', 'snapshot', 'live', 'output'):
        p.add_argument('--' + name, type=Path, required=True)
    p.add_argument('--cwd', type=Path, required=True)
    p.add_argument('--generated', type=Path, action='append', default=[])
    p.add_argument('--toolchain', type=Path, action='append', default=[])
    args = p.parse_args()
    result = prove(args)
    args.output.write_text(json.dumps(result, indent=2, ensure_ascii=False) + '\n')
    print(json.dumps({k: result[k] for k in ('ok', 'artifactSha256', 'dependencyCount', 'authoredCount', 'errors')}, ensure_ascii=False))
    return 0 if result['ok'] else 1


if __name__ == '__main__':
    raise SystemExit(main())
