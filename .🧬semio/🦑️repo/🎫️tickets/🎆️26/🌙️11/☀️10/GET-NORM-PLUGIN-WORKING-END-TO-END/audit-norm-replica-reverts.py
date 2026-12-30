#!/usr/bin/env python3
"""🔎 Read-only audit of norm plugin files whose kept replica-lost versions may hold content missing from the live file.

Sources: .cache/f/lost (kept lost versions), .cache/f/lost/stale-writes.jsonl, .cache/f/conflicts.json, .cache/f/held-stale.jsonl.
Writes norm-replica-reverts-2026-12-22.md next to this script. Modifies nothing else.
"""
import collections
import datetime
import hashlib
import json
import os
import re
import unicodedata

REPORT_NAME = 'norm-replica-reverts-2026-12-22.md'


def nfc(text):
    return unicodedata.normalize('NFC', text)


def find_root(start):
    path = start
    while True:
        if os.path.isdir(os.path.join(path, '.cache', 'f', 'lost')):
            return path
        parent = os.path.dirname(path)
        if parent == path:
            raise SystemExit('repository root with .cache/f/lost not found')
        path = parent


def iso_ms(ms):
    if ms is None:
        return 'unknown'
    return datetime.datetime.fromtimestamp(ms / 1000).astimezone().strftime('%Y-%m-%d %H:%M:%S %Z')


def is_text(data):
    if b'\x00' in data:
        return False
    try:
        data.decode('utf-8')
    except UnicodeDecodeError:
        return False
    return True


def nonblank_lines(data):
    return [line for line in data.decode('utf-8').splitlines() if line.strip()]


def trim(text, limit=140):
    text = text.strip()
    return text if len(text) <= limit else text[: limit - 3] + '...'


def norm_prefix(root, conflicts, stale):
    paths = [nfc(c['path']) for c in conflicts] + [nfc(s['path']) for s in stale]
    for path in paths:
        parts = path.split('/')
        for i in range(1, len(parts)):
            if parts[i].endswith('norm') and parts[i - 1].endswith('plugins'):
                prefix = parts[: i + 1]
                if os.path.isdir(os.path.join(root, *prefix)):
                    return prefix
    raise SystemExit('norm plugin folder not found in ledgers')


def norm_label(rest):
    if len(rest) > 2 and rest[0].endswith('artifacts'):
        return rest[1]
    return '(plugin-level) ' + rest[0] if rest else '(plugin root)'


def scan_lost(lost_dir, prefix):
    versions = collections.defaultdict(list)
    for top in sorted(os.listdir(lost_dir)):
        full = os.path.join(lost_dir, top)
        base = os.path.join(full, *prefix)
        if not os.path.isdir(full) or not os.path.isdir(base):
            continue
        stamp_match = re.match(r'(\d+)', top)
        origin_match = re.search(r'-(g1-[A-Za-z0-9]+|server)$', top)
        for dirpath, _dirnames, filenames in os.walk(base):
            for name in filenames:
                if name == 'Cargo.lock':
                    continue
                absolute = os.path.join(dirpath, name)
                rel = nfc('/'.join(os.path.relpath(absolute, full).split(os.sep)))
                versions[rel].append({
                    'top': top,
                    'stamp': int(stamp_match.group(1)) if stamp_match else None,
                    'dir_origin': origin_match.group(1) if origin_match else None,
                    'abs': absolute,
                })
    return versions


def load_info(rel, version, stale_idx, conf_idx, kept_idx):
    with open(version['abs'], 'rb') as handle:
        data = handle.read()
    digest = hashlib.sha256(data).hexdigest()
    led = stale_idx.get((rel, digest))
    conf = conf_idx.get((rel, digest))
    kept = kept_idx.get(nfc(version['abs']))
    if led:
        time_ms, origin, source = led['atMs'], led['loser']['origin'], 'stale-writes'
        head = led['head']['sha256']
    elif conf:
        time_ms, origin, source = conf['atMs'], conf['loserOrigin'], 'conflicts.json'
        head = conf['winnerSha256']
    else:
        time_ms, origin, source = version['stamp'], version['dir_origin'], 'dir name (no ledger match)'
        head = None
    return {
        'top': version['top'],
        'data': data,
        'sha': digest,
        'time': time_ms,
        'origin': origin or 'unknown',
        'source': source,
        'head': head,
        'kept_record': kept is not None,
        'ledger_match': bool(led or conf),
    }


def classify(rel, infos, live, live_mtime):
    latest = infos[0]
    if live is None:
        cls, basis = 'UNCLEAR', 'live file absent; the deletion may be intentional'
        miss, extra = [], []
    elif latest['data'] == live:
        cls, basis = 'IDENTICAL', 'latest lost version is byte-identical to live'
        miss, extra = [], []
    elif is_text(latest['data']) and is_text(live):
        lost_lines = latest['data'].decode('utf-8').splitlines()
        live_lines = live.decode('utf-8').splitlines()
        lost_set = {line for line in lost_lines if line.strip()}
        live_set = {line for line in live_lines if line.strip()}
        miss = [line for line in dict.fromkeys(lost_lines) if line.strip() and line not in live_set]
        extra = live_set - lost_set
        if not miss:
            cls, basis = 'IDENTICAL-OR-COVERED', 'live already contains every non-blank line of the latest lost version'
        else:
            newer = latest['time'] is not None and live_mtime is not None and latest['time'] > live_mtime
            superset = not extra
            if newer or superset:
                cls = 'LIVE MAY BE REVERTED'
                reasons = []
                if newer:
                    reasons.append('lost version recorded after live file mtime')
                if superset:
                    reasons.append('live is a strict subset of lost version')
                basis = '; '.join(reasons)
            else:
                cls, basis = 'UNCLEAR', 'diverged: live has lines absent from lost, and lost is not newer'
    else:
        if latest['data'] == live:
            cls, basis = 'IDENTICAL', 'identical binary content'
        else:
            cls, basis = 'UNCLEAR', 'binary content differs; no line comparison possible'
        miss, extra = [], set()
    return cls, basis, miss, extra


def older_notes(infos, live):
    latest = infos[0]
    notes = []
    if live is not None and is_text(live):
        live_set = set(nonblank_lines(live))
    else:
        live_set = set()
    latest_set = set(nonblank_lines(latest['data'])) if is_text(latest['data']) else set()
    for older in infos[1:]:
        when = f"{iso_ms(older['time'])} from {older['origin']}"
        if older['data'] == latest['data']:
            notes.append(f"older lost version {when} is identical to latest lost version")
            continue
        if not is_text(older['data']):
            notes.append(f"older lost version {when} differs (binary)")
            continue
        unique = set(nonblank_lines(older['data'])) - latest_set - live_set
        if unique:
            sample = ' / '.join(trim(line, 80) for line in sorted(unique)[:2])
            notes.append(f"MATTERS: older lost version {when} has {len(unique)} lines absent from latest lost and live (e.g. {sample})")
        else:
            notes.append(f"older lost version {when} differs only in lines present in latest lost or live")
    return notes


def main():
    here = os.path.dirname(os.path.abspath(__file__))
    root = find_root(here)
    fdir = os.path.join(root, '.cache', 'f')
    lost_dir = os.path.join(fdir, 'lost')
    with open(os.path.join(fdir, 'conflicts.json'), encoding='utf-8') as handle:
        conflicts = json.load(handle)['conflicts']
    stale = []
    with open(os.path.join(lost_dir, 'stale-writes.jsonl'), encoding='utf-8') as handle:
        for line in handle:
            if line.strip():
                stale.append(json.loads(line))

    prefix = norm_prefix(root, conflicts, stale)
    prefix_str = '/'.join(prefix) + '/'
    stale_idx = {(nfc(s['path']), s['loser']['sha256']): s for s in stale}
    conf_idx = {(nfc(c['path']), c['loserSha256']): c for c in conflicts}
    kept_idx = {nfc(c['kept']): c for c in conflicts if c.get('kept')}

    versions = scan_lost(lost_dir, prefix)
    missing_kept = collections.defaultdict(list)
    for c in conflicts:
        rel = nfc(c['path'])
        if c.get('kept') and rel.startswith(prefix_str) and not os.path.isfile(c['kept']):
            missing_kept[rel].append(c['kept'])
    no_kept_norm = sum(1 for c in conflicts if not c.get('kept') and nfc(c['path']).startswith(prefix_str))

    held_norm = 0
    held_unmatched = 0
    lost_shas = collections.defaultdict(set)
    for rel, vers in versions.items():
        for v in vers:
            with open(v['abs'], 'rb') as handle:
                lost_shas[rel].add(hashlib.sha256(handle.read()).hexdigest())
    with open(os.path.join(fdir, 'held-stale.jsonl'), encoding='utf-8') as handle:
        for line in handle:
            if 'norm' not in line:
                continue
            entry = json.loads(line)
            rel = nfc(entry['path'])
            if not rel.startswith(prefix_str):
                continue
            held_norm += 1
            if entry.get('sha256') not in lost_shas.get(rel, set()):
                held_unmatched += 1

    stale_missing = collections.defaultdict(list)
    for s in stale:
        rel = nfc(s['path'])
        if rel.startswith(prefix_str) and s['loser']['sha256'] not in lost_shas.get(rel, set()):
            stale_missing[rel].append(s['loser']['sha256'][:12])

    targets = set(versions) | set(missing_kept) | set(stale_missing)
    results = []
    for rel in sorted(targets):
        live_abs = os.path.join(root, *rel.split('/'))
        live = None
        live_mtime = None
        if os.path.isfile(live_abs):
            with open(live_abs, 'rb') as handle:
                live = handle.read()
            live_mtime = int(os.stat(live_abs).st_mtime * 1000)
        parts = rel.split('/')[len(prefix):]
        label = norm_label(parts)
        gaps = []
        if missing_kept.get(rel):
            gaps.append(f'{len(missing_kept[rel])} ledger-kept copy(ies) not on disk')
        if stale_missing.get(rel):
            gaps.append(f'{len(stale_missing[rel])} stale-writes loser version(s) not on disk (sha prefix {", ".join(stale_missing[rel])})')
        if not versions.get(rel):
            results.append({'rel': rel, 'norm': label, 'cls': 'LOST CONTENT UNAVAILABLE',
                            'basis': 'no lost copy on disk: ' + '; '.join(gaps),
                            'infos': [], 'live_mtime': live_mtime, 'miss': [], 'extra': 0, 'older': [], 'live_exists': live is not None})
            continue
        infos = [load_info(rel, v, stale_idx, conf_idx, kept_idx) for v in versions[rel]]
        infos.sort(key=lambda i: i['time'] or 0, reverse=True)
        cls, basis, miss, extra = classify(rel, infos, live, live_mtime)
        if gaps:
            basis += '; ' + '; '.join(gaps)
        results.append({'rel': rel, 'norm': label, 'cls': cls, 'basis': basis, 'infos': infos,
                        'live_mtime': live_mtime, 'miss': miss, 'extra': len(extra),
                        'older': older_notes(infos, live), 'live_exists': live is not None})

    counts = collections.Counter(r['cls'] for r in results)
    lines = []
    lines.append('# 📜 Norm replica reverts audit (2026-12-22)')
    lines.append('')
    lines.append(f'Repository root: `{root}`. Full path = repository root + `/` + path below. Cargo.lock skipped.')
    lines.append('')
    lines.append('Method: every file under the norm plugin folder found in `.cache/f/lost/*` (all dated entries, `sweep` included) is compared with the live file. Latest lost version first; older versions noted when they carry lines absent from both. Times: lost = `atMs` from `stale-writes.jsonl` or `conflicts.json` when the kept file hash matches a ledger loser hash, otherwise the lost directory stamp. Live = file mtime. Heuristic: a path is LIVE MAY BE REVERTED when the latest lost version has non-blank lines absent from live and either it was recorded after the live mtime or live is a strict subset of it. Mtime is the sync write time and can be misleading.')
    lines.append('')
    lines.append('## Counts per class')
    lines.append('')
    lines.append('| Class | Paths |')
    lines.append('| --- | --- |')
    for cls in ['IDENTICAL', 'IDENTICAL-OR-COVERED', 'LIVE MAY BE REVERTED', 'UNCLEAR', 'LOST CONTENT UNAVAILABLE']:
        lines.append(f'| {cls} | {counts.get(cls, 0)} |')
    lines.append(f'| total | {len(results)} |')
    lines.append('')
    lines.append('## LIVE MAY BE REVERTED (by norm)')
    lines.append('')
    by_norm = collections.defaultdict(list)
    for r in results:
        by_norm[r['norm']].append(r)
    for norm in sorted(by_norm):
        reverts = [r for r in by_norm[norm] if r['cls'] == 'LIVE MAY BE REVERTED']
        if not reverts:
            continue
        lines.append(f'### {norm}')
        lines.append('')
        for r in reverts:
            lines.append(f'- `{r["rel"]}`')
        lines.append('')
    if not any(r['cls'] == 'LIVE MAY BE REVERTED' for r in results):
        lines.append('None.')
        lines.append('')
    lines.append('## Details per norm')
    lines.append('')
    for norm in sorted(by_norm):
        lines.append(f'### {norm}')
        lines.append('')
        lines.append('| Path | Class | Latest lost (time, origin, versions) | Live mtime | Missing / extra lines | Basis and notes |')
        lines.append('| --- | --- | --- | --- | --- | --- |')
        for r in by_norm[norm]:
            if r['infos']:
                top = r['infos'][0]
                lost_cell = f"{iso_ms(top['time'])}, {top['origin']}, {len(r['infos'])} version(s), {top['source']}"
            else:
                lost_cell = 'none on disk'
            live_cell = iso_ms(r['live_mtime']) if r['live_exists'] else 'live absent'
            counts_cell = f"{len(r['miss'])} / {r['extra']}"
            notes = [r['basis']] + r['older']
            if r['miss']:
                notes.append('missing sample: ' + ' / '.join(trim(x, 80) for x in r['miss'][:2]))
            note_cell = ' <br> '.join(n.replace('|', '\\|') for n in notes)
            lines.append(f"| `{r['rel']}` | {r['cls']} | {lost_cell} | {live_cell} | {counts_cell} | {note_cell} |")
        lines.append('')
    lines.append('## Not checked')
    lines.append('')
    lines.append(f'- `conflicts.json` norm entries with no kept copy (`kept` null, content not retained): {no_kept_norm}. Not compared.')
    lines.append(f'- `held-stale.jsonl` norm entries: {held_norm}; of these {held_unmatched} have a hash with no kept file under `lost/`. Those carry hashes only and were not compared.')
    lines.append('- `lost/*/index-*` and `index-*` files are git-index binaries, not kept versions. Not compared.')
    lines.append('- `.cache/f/conflicts/events.jsonl` (160 MB) was not parsed; it holds the conflict events, not file content.')
    lines.append('- Which version is correct was not decided where the class is UNCLEAR.')
    lines.append('')
    with open(os.path.join(here, REPORT_NAME), 'w', encoding='utf-8') as handle:
        handle.write('\n'.join(lines))
    print(f'paths compared: {len(results)}')
    for cls in ['IDENTICAL', 'IDENTICAL-OR-COVERED', 'LIVE MAY BE REVERTED', 'UNCLEAR', 'LOST CONTENT UNAVAILABLE']:
        print(f'{cls}: {counts.get(cls, 0)}')
    for r in results:
        if r['cls'] == 'LIVE MAY BE REVERTED':
            print(f"REVERT [{r['norm']}] {r['rel']}")


if __name__ == '__main__':
    main()
