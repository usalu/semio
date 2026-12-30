import importlib.util, json, pathlib, stat, sys

sys.dont_write_bytecode = True
spec = importlib.util.spec_from_file_location('visible', pathlib.Path(__file__).with_name('custody-visible.py'))
visible = importlib.util.module_from_spec(spec)
spec.loader.exec_module(visible)


def main(root, recovery, scratch, report, *supplements):
    """🗂️ Compare current tracked-file metadata with ordered custody receipts."""
    root, recovery, scratch, report = map(pathlib.Path, (root, recovery, scratch, report))
    prior = {}
    for folder in ('g1-m12-20261227-visible', 'g1-m12-20261227-current-42', 'g1-m12-20261227-supplement', 'g1-m12-20261227-live-download-claims', *supplements):
        path = recovery / folder / 'manifest.jsonl'
        with path.open() as f:
            for line in f:
                row = json.loads(line)
                if row.get('metadata') and (row.get('kind') == 'file' or 'clone_sha256' in row):
                    prior[row['path']] = row['metadata']
    entries = visible.enumerate_status(root, scratch)
    names = sorted({name for state, name, _ in entries if state != '??'})
    changed, unchanged, absent, other = [], 0, [], []
    keys = ('dev', 'ino', 'size', 'mtime_ns', 'ctime_ns')
    for name in names:
        try:
            s = (root / name).lstat()
            if not stat.S_ISREG(s.st_mode):
                other.append(name)
                continue
            data = {'dev': s.st_dev, 'ino': s.st_ino, 'size': s.st_size, 'mtime_ns': s.st_mtime_ns, 'ctime_ns': s.st_ctime_ns}
            baseline = prior.get(name)
            if baseline and all(baseline[key] == data[key] for key in keys):
                unchanged += 1
            else:
                changed.append({'path': name, 'size': s.st_size, 'had_prior': baseline is not None})
        except FileNotFoundError:
            absent.append(name)
    with report.open('x') as out:
        out.write('# Incremental tracked-file observation\n\n')
        out.write('Read-only Git status and lstat comparison with selected earlier custody manifests. Metadata equality is not a content hash and live paths may change after this observation. Ignored and untracked paths are outside this report. Source-first custody is not used as a baseline here.\n\n')
        out.write(f'Tracked status paths: {len(names)}. Same captured metadata: {unchanged}. New or changed metadata: {len(changed)}. Absent: {len(absent)}. Non-regular: {len(other)}. Changed bytes at observation: {sum(row["size"] for row in changed)}.\n\n')
        for row in changed:
            out.write(f'- `{row["path"]}`: {row["size"]} bytes; earlier selected custody: {row["had_prior"]}.\n')
        for name in other:
            out.write(f'- Non-regular: `{name}`.\n')
    print(json.dumps({'tracked': len(names), 'same_metadata': unchanged, 'changed': len(changed), 'absent': len(absent), 'other': len(other), 'changed_bytes': sum(row['size'] for row in changed)}))


if __name__ == '__main__':
    main(*sys.argv[1:])
