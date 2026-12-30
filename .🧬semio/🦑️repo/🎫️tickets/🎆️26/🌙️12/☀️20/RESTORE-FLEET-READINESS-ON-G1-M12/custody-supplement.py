import importlib.util, json, pathlib, stat, sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('current', pathlib.Path(__file__).with_name('custody-current.py'))
current = importlib.util.module_from_spec(spec)
spec.loader.exec_module(current)


def main(root, report, selection, output):
    root, report, selection = map(pathlib.Path, (root, report, selection))
    names = []
    skipped = []
    for line in report.read_text().splitlines():
        prefix = '- Source error: `'
        if not line.startswith(prefix):
            continue
        name = line[len(prefix):].split('`', 1)[0]
        if name == '.cache' or name.startswith('.cache/') or name.startswith('.🧬semio/🦑️repo/⚡️cache') or '/🗑️generated/' in name:
            continue
        try:
            if stat.S_ISREG((root / name).lstat().st_mode):
                names.append(name)
            else:
                skipped.append({'path': name, 'reason': 'not regular'})
        except OSError as error:
            skipped.append({'path': name, 'reason': str(error)})
    if not names or len(names) > 100:
        raise RuntimeError('invalid supplement selection')
    selection.mkdir()
    (selection / 'skipped.json').write_text(json.dumps(skipped, ensure_ascii=True))
    with (selection / 'verification.jsonl').open('x') as out:
        for name in sorted(set(names)):
            out.write(json.dumps({'path': name, 'ok': False}, ensure_ascii=True) + '\n')
    return current.main(root, selection, output, 'current non-cache source recheck exceptions; not an atomic or independent backup')


if __name__ == '__main__':
    raise SystemExit(main(*sys.argv[1:]))
