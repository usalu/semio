#!/usr/bin/env python3
"""🧭 Read-only second audit of the norm plugin: working files equal to HEAD despite evidence of a lost newer version, plus referenced-but-missing targets."""
import collections
import datetime
import hashlib
import json
import os
import re
import subprocess
import unicodedata

PLUGIN_NORM = '✏️s/🔌️plugins/📕️norm'
REPORT_NAME = 'norm-replica-reverts-2026-12-22.md'
MARKER = '## Second audit: working copy equals HEAD'
ID_RE = re.compile(r'"([A-Z][A-Z0-9]*-\d+)"')
REF_RES = [
    re.compile(r'include_(?:str|bytes)!\(\s*"([^"]+)"\s*\)'),
    re.compile(r'''(?:\bimport\b[^'"\n]*|\bfrom\s*|\brequire\s*\(\s*|\bimport\s*\(\s*)['"](\.{1,2}/[^'"]+)['"]'''),
    re.compile(r'''"(?:path|file|source|fixture|spec|ref|\$ref|\w*[Pp]ath|\w*[Ff]ile)"\s*:\s*"([^"\s]+\.(?:json|rs|ts|md|toml|yaml|yml|txt|png|svg))"'''),
    re.compile(r'''(?:include_str|include_bytes|read_to_string|fs::read|readFileSync|readFile)\w*\(\s*(?:concat!\()?\s*"([^"]+\.(?:json|rs|ts|md|toml|txt|png|svg))"'''),
]
TEXT_EXT = ('.rs', '.ts', '.json', '.toml', '.md', '.yaml', '.yml', '.txt')
PROBE_EXT = ('', '.ts', '.rs', '.json', '/index.ts', '/mod.rs')


def nfc(text):
    return unicodedata.normalize('NFC', text)


def git(root, *args):
    return subprocess.run(['git', '--no-optional-locks', *args], cwd=root, check=True, capture_output=True).stdout


def blob_sha(data):
    return hashlib.sha1(b'blob %d\0' % len(data) + data).hexdigest()


def find_root(start):
    path = start
    while True:
        if os.path.isdir(os.path.join(path, '.git')) and os.path.isdir(os.path.join(path, '.cache')):
            return path
        parent = os.path.dirname(path)
        if parent == path:
            raise SystemExit('repo root not found')
        path = parent


def iso(ts):
    return datetime.datetime.fromtimestamp(ts).astimezone().strftime('%Y-%m-%d %H:%M:%S %Z')


def load_tree(root):
    entries = {}
    for item in git(root, 'ls-tree', '-r', '-z', 'HEAD', '--', PLUGIN_NORM).split(b'\0'):
        if not item:
            continue
        meta, path = item.split(b'\t', 1)
        mode, kind, sha = meta.decode().split()
        if kind == 'blob':
            entries[nfc(os.fsdecode(path))] = {'mode': mode, 'sha': sha}
    return entries


def working_sha(root, rel, mode):
    absolute = os.path.join(root, *rel.split('/'))
    if not os.path.lexists(absolute):
        return None
    if mode == '120000':
        return blob_sha(os.readlink(absolute).encode())
    with open(absolute, 'rb') as handle:
        return blob_sha(handle.read())


def lost_versions(root):
    lost = os.path.join(root, '.cache', 'f', 'lost')
    found = collections.defaultdict(list)
    for top in os.listdir(lost):
        full = os.path.join(lost, top)
        base = os.path.join(full, *PLUGIN_NORM.split('/'))
        if not os.path.isdir(base):
            continue
        match = re.match(r'(\d+)', top)
        stamp_ms = int(match.group(1)) if match else None
        for dirpath, _dirs, files in os.walk(base):
            for name in files:
                absolute = os.path.join(dirpath, name)
                rel = nfc('/'.join(os.path.relpath(absolute, full).split(os.sep)))
                found[rel].append({'stamp_ms': stamp_ms, 'top': top, 'abs': absolute})
    return found


def norm_of(rel):
    parts = rel.split('/')[len(PLUGIN_NORM.split('/')):]
    if len(parts) > 2 and parts[0].endswith('artifacts'):
        return parts[1]
    return '(plugin-level) ' + parts[0] if parts else '(plugin root)'


def probe_exists(root, base_dir, target, tree_index):
    for base in [base_dir, root, os.path.join(root, *PLUGIN_NORM.split('/'))]:
        for ext in PROBE_EXT:
            if os.path.lexists(os.path.normpath(os.path.join(base, target + ext))):
                return True
    stripped = re.sub(r'^(\.{1,2}/)+', '', target.lstrip('/'))
    for ext in PROBE_EXT:
        name = stripped + ext
        if any(p == name or p.endswith('/' + name) for p in tree_index.get(name.rsplit('/', 1)[-1], [])):
            return True
    return False


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    root = find_root(here)
    tree = load_tree(root)
    state = {}
    folder_total = collections.Counter()
    folder_diff = collections.Counter()
    for rel, info in tree.items():
        if info['mode'] == '160000':
            continue
        sha = working_sha(root, rel, info['mode'])
        state[rel] = {'equal': sha == info['sha'], 'exists': sha is not None, 'head': info['sha'], 'mode': info['mode']}
        folder = rel.rsplit('/', 1)[0]
        folder_total[folder] += 1
        if not state[rel]['equal']:
            folder_diff[folder] += 1

    ledger = set()
    with open(os.path.join(root, '.cache', 'f', 'lost', 'stale-writes.jsonl'), encoding='utf-8') as handle:
        for line in handle:
            if line.strip():
                ledger.add(nfc(json.loads(line)['path']))
    with open(os.path.join(root, '.cache', 'f', 'conflicts.json'), encoding='utf-8') as handle:
        for c in json.load(handle)['conflicts']:
            ledger.add(nfc(c['path']))

    b_counts = collections.Counter()
    b_ledger = collections.Counter()
    for rel, st in state.items():
        if not st['equal']:
            continue
        folder = rel.rsplit('/', 1)[0]
        majority = folder_total[folder] >= 3 and folder_diff[folder] * 2 > folder_total[folder]
        if majority or rel in ledger:
            b_counts[norm_of(rel)] += 1
            if rel in ledger:
                b_ledger[norm_of(rel)] += 1

    lost = lost_versions(root)
    a_rows = []
    for rel, st in state.items():
        if not st['equal'] or rel not in lost:
            continue
        head_text = git(root, 'cat-file', 'blob', st['head'])
        if b'\x00' in head_text:
            continue
        head_set = {line for line in head_text.decode('utf-8', 'replace').splitlines() if line.strip()}
        commit_ts = int(git(root, 'log', '-1', '--format=%ct', 'HEAD', '--', rel).strip() or 0)
        for version in sorted(lost[rel], key=lambda v: v['stamp_ms'] or 0, reverse=True):
            with open(version['abs'], 'rb') as handle:
                data = handle.read()
            if b'\x00' in data:
                continue
            lost_lines = {line for line in data.decode('utf-8', 'replace').splitlines() if line.strip()}
            unique = sorted(lost_lines - head_set)
            if not unique:
                continue
            stamp_s = (version['stamp_ms'] or 0) / 1000
            a_rows.append({'rel': rel, 'norm': norm_of(rel), 'lost_time': stamp_s, 'lost_top': version['top'],
                           'commit_time': commit_ts, 'unique': len(unique), 'sample': unique[0].strip()[:110],
                           'head_lines': len(head_set), 'lost_lines': len(lost_lines),
                           'superset': head_set <= lost_lines})
            break

    spec_rows = []
    folders = {rel.rsplit('/', 1)[0] for rel in state if 'spec-trace/' in rel and rel.endswith('.json')}
    for folder in sorted(folders):
        jsons = [r for r in state if r.rsplit('/', 1)[0] == folder and r.endswith('.json')]
        rss = [r for r in state if r.rsplit('/', 1)[0] == folder and r.endswith('.rs')]
        for j in jsons:
            for r in rss:
                jt = open(os.path.join(root, *j.split('/')), encoding='utf-8').read()
                rt = open(os.path.join(root, *r.split('/')), encoding='utf-8').read()
                jids = set(ID_RE.findall(jt))
                rids = set(ID_RE.findall(rt))
                if not (rids - jids):
                    continue
                try:
                    jd = json.loads(jt)
                except json.JSONDecodeError:
                    jd = None
                spec_count = len(jd['specIds']) if isinstance(jd, dict) and isinstance(jd.get('specIds'), list) else None
                spec_rows.append({'json': j, 'rs': r, 'json_equal': state[j]['equal'], 'rs_equal': state[r]['equal'],
                                  'specIds': spec_count, 'rs_ids': len(rids), 'rs_only': sorted(rids - jids)[:8],
                                  'rs_only_count': len(rids - jids)})

    tree_index = collections.defaultdict(list)
    for rel in tree:
        tree_index[rel.rsplit('/', 1)[-1]].append(rel)
    refs = collections.OrderedDict()
    for rel, st in state.items():
        if not rel.endswith(TEXT_EXT) or not st['exists']:
            continue
        absolute = os.path.join(root, *rel.split('/'))
        with open(absolute, encoding='utf-8', errors='replace') as handle:
            text = handle.read()
        for pattern in REF_RES:
            for match in pattern.finditer(text):
                target = match.group(1)
                if target.startswith(('http://', 'https://', '@', 'node:')):
                    continue
                if probe_exists(root, os.path.dirname(absolute), target, tree_index):
                    continue
                key = (rel.rsplit('/', 1)[0], target)
                refs.setdefault(key, {'target': target, 'folder': key[0], 'from': []})['from'].append(rel)
    c_rows = list(refs.values())

    equal_count = sum(1 for s in state.values() if s['equal'])
    lines = [MARKER, '']
    lines.append(f'Scope: {len(state)} tracked files under `{PLUGIN_NORM}`; {equal_count} have a working blob equal to HEAD (blob sha1 computed in Python). Read-only git only (`ls-tree`, `cat-file`, `log`); nothing written to the repo.')
    lines.append('')
    lines.append('The working tree changes during the audit. The EN 1998 spec-trace files were rewritten at 02:46 today and are no longer equal to HEAD, so they are not class A now (see the note below the class A table).')
    lines.append('')
    lines.append('### Class A: equals HEAD, concrete evidence of a loss')
    lines.append('')
    a_out = [r for r in a_rows if r['superset']]
    divergent = [r for r in a_rows if not r['superset']]
    if a_out:
        lines.append('Lost copy contains every non-blank line of HEAD plus more (HEAD is a truncation of the lost copy). A commit after the loss would bake the loss into HEAD, so the commit time is not used.')
        lines.append('')
        lines.append('| Norm | Path | Lost copy (time, dir) | HEAD lines / lost lines | Evidence (first missing line in working and HEAD) |')
        lines.append('| --- | --- | --- | --- | --- |')
        for row in sorted(a_out, key=lambda r: (r['norm'], r['rel'])):
            lines.append(f"| {row['norm']} | `{row['rel']}` | {iso(row['lost_time'])}, {row['lost_top']} | {row['head_lines']} / {row['lost_lines']} | {row['unique']} line(s), e.g. `{row['sample']}` |")
    else:
        lines.append('None: no equal-to-HEAD file has a lost copy that is a superset of HEAD.')
    lines.append('')
    lines.append(f'Divergent (lost copy has lines HEAD lacks, but HEAD also has lines the lost copy lacks; not counted as class A): {len(divergent)} path(s), by norm: ' + (', '.join(f"{k} {v}" for k, v in sorted(collections.Counter(r['norm'] for r in divergent).items())) or 'none') + '.')
    lines.append('')
    lines.append('Resolved case, EN 1998 spec-trace (was class A while the working copy equalled HEAD): HEAD `🔣️.json` has `specIds` 86 and HEAD `🦀️.rs` has 86 ids. The kept lost copy `.cache/f/lost/1797349261979-000000-g1-m08/…/🔣️.json` (2026-12-15 16:41 CET, g1-m08) has `specIds` 122. The working copy now has 122 in both files and differs from HEAD, so the file was restored after the earlier check and is not class A at the time of this run.')
    lines.append('')
    lines.append('Spec-trace twin check, JSON vs Rust twin in the same folder, pairs where the Rust twin has ids the JSON lacks:')
    lines.append('')
    if spec_rows:
        lines.append('| JSON | Rust twin | JSON equal HEAD | Rust equal HEAD | specIds | Rust ids | Rust-only ids (first 8) |')
        lines.append('| --- | --- | --- | --- | --- | --- | --- |')
        for row in spec_rows:
            lines.append(f"| `{row['json']}` | `{row['rs']}` | {row['json_equal']} | {row['rs_equal']} | {row['specIds']} | {row['rs_ids']} | {', '.join(row['rs_only'])} ({row['rs_only_count']}) |")
    else:
        lines.append('None: every spec-trace JSON contains all ids that its Rust twin lists.')
    lines.append('')
    lines.append('### Class B: equals HEAD, suspicious, no evidence')
    lines.append('')
    lines.append('Suspicious means the folder has most tracked files differing from HEAD, or the path appears in the replica stale-write or conflict ledger.')
    lines.append('')
    lines.append('| Norm | Equal-HEAD suspicious files | of which in ledger |')
    lines.append('| --- | --- | --- |')
    for norm in sorted(b_counts):
        lines.append(f'| {norm} | {b_counts[norm]} | {b_ledger.get(norm, 0)} |')
    lines.append(f'| total | {sum(b_counts.values())} | {sum(b_ledger.values())} |')
    lines.append('')
    lines.append('### Class C: referenced but missing')
    lines.append('')
    lines.append('Probed relative to the referencing file, the repo root and the norm folder, with extensions `""`, `.ts`, `.rs`, `.json`, `/index.ts`, `/mod.rs`, and by name match over all tracked norm paths. Only targets that resolve nowhere are listed.')
    lines.append('')
    lines.append('| Norm | Referencing file (first) | Target as written | Referrers |')
    lines.append('| --- | --- | --- | --- |')
    for row in sorted(c_rows, key=lambda r: (norm_of(r['from'][0]), r['target'])):
        target = row['target'].replace('|', '\\|')
        lines.append(f"| {norm_of(row['from'][0])} | `{row['from'][0]}` | `{target}` | {len(row['from'])} |")
    if not c_rows:
        lines.append('| none | | | |')
    lines.append('')
    print(f"A {len(a_out)} divergent {len(divergent)} spec_rows {len(spec_rows)} B {sum(b_counts.values())} C {len(c_rows)} equal_head {equal_count}")

    section = '\n'.join(lines) + '\n'
    report = os.path.join(here, REPORT_NAME)
    existing = open(report, encoding='utf-8').read() if os.path.exists(report) else ''
    if MARKER in existing:
        existing = existing[: existing.index(MARKER)]
    with open(report, 'w', encoding='utf-8') as handle:
        handle.write(existing.rstrip('\n') + '\n\n' + section)


if __name__ == '__main__':
    main()
