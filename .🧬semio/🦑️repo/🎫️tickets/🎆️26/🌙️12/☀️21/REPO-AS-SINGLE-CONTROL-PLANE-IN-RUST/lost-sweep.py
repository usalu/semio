#!/usr/bin/env python3
"""🧹 Lost-copy sweep: compares .cache/f/lost entries (>= 2026-12-20) with the live tree and HEAD, lists definitions that exist nowhere in the tree."""
import glob
import json
import os
import re
import subprocess
import sys
import time
from datetime import datetime

ROOT = '/Users/ueli/Documents/semio'
LOST = os.path.join(ROOT, '.cache', 'f', 'lost')
SINCE = datetime(2026, 12, 20)
MAX_BYTES = 1_500_000
TOKEN = re.compile(r'[\w$]+')
SKIP_DIRS = {'.cache', '.git', 'node_modules', 'target', '.venv', 'venv', 'dist', 'build', '.next', 'coverage', '__pycache__'}
CODE_EXT = {'.rs', '.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs', '.py', '.sh', '.kt', '.swift', '.json', '.toml', '.yml', '.yaml'}
LOCK_NAMES = {'package-lock.json', 'pnpm-lock.yaml', 'yarn.lock', 'Cargo.lock'}

RS = re.compile(r'^\s*(?:pub(?:\([^)]*\))?\s+)?(?:default\s+)?(?:async\s+|unsafe\s+|const\s+|extern\s+(?:"[^"]*"\s+)?)*(fn|struct|enum|trait|type|const|static|mod|union|macro_rules!)\s*([A-Za-z_]\w*)')
TS = re.compile(r'\b(?:function\*?|class|interface|type|enum|const|let|var|namespace)\s+([A-Za-z_$][\w$]*)')
TEST = re.compile(r'\b(?:it|test|describe)(?:\.\w+)?\s*\(\s*([\'"`])(.+?)\1')
PY = re.compile(r'^\s*(?:async\s+)?(def|class)\s+([A-Za-z_]\w*)')
SH = re.compile(r'^\s*(?:function\s+)?([A-Za-z_][\w-]*)\s*\(\)\s*\{?')
KS = re.compile(r'\b(fun|class|object|interface|struct|protocol|enum|func|typealias)\s+(?:<[^>]*>\s*)?(?:[\w.]+\.)?([A-Za-z_]\w*)')
JK = re.compile(r'"([^"\\\n]{1,160})"\s*:')
MD = re.compile(r'^(#{1,6})\s+(.+?)\s*$')
KV = re.compile(r'^\s*([A-Za-z_][\w.-]*)\s*[:=]')


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def defs(ext, text):
    out = []
    for i, line in enumerate(text.splitlines(), 1):
        if ext == '.rs':
            for m in RS.finditer(line):
                out.append((m.group(1), m.group(2), i))
        elif ext in ('.ts', '.tsx', '.js', '.jsx', '.mjs', '.cjs'):
            for m in TS.finditer(line):
                out.append(('ts', m.group(1), i))
            for m in TEST.finditer(line):
                out.append(('test', m.group(2), i))
        elif ext == '.py':
            m = PY.match(line)
            if m:
                out.append((m.group(1), m.group(2), i))
        elif ext == '.sh':
            m = SH.match(line)
            if m:
                out.append(('sh', m.group(1), i))
        elif ext in ('.kt', '.swift'):
            for m in KS.finditer(line):
                out.append((m.group(1), m.group(2), i))
        elif ext == '.json':
            for m in JK.finditer(line):
                out.append(('key', m.group(1), i))
        elif ext == '.md':
            m = MD.match(line)
            if m:
                out.append(('heading', m.group(2), i))
        elif ext in ('.toml', '.yml', '.yaml'):
            m = KV.match(line)
            if m:
                out.append(('key', m.group(1), i))
    return out


def tree_files():
    for dp, dns, fns in os.walk(ROOT):
        rel_dir = os.path.relpath(dp, ROOT)
        dns[:] = [d for d in dns if d not in SKIP_DIRS and 'generated' not in d and 'tickets' not in d and not ('⚡' in d and 'cache' in d)]
        for f in fns:
            rel = os.path.normpath(os.path.join(rel_dir, f))
            if f.endswith('.lock') or f in LOCK_NAMES or 'generated' in rel:
                continue
            ext = os.path.splitext(f)[1]
            if ext in CODE_EXT:
                yield rel, ext


def read(p):
    try:
        with open(p, 'rb') as fh:
            return fh.read()
    except OSError:
        return None


def small(p):
    try:
        return os.path.isfile(p) and os.path.getsize(p) <= MAX_BYTES
    except OSError:
        return False


def skip_lost_path(path):
    name = os.path.basename(path)
    if 'tickets/' in path and not name.endswith(('.py', '.sh')):
        return True
    if name in LOCK_NAMES or name.endswith('.lock') or 'generated' in path or '/dist/' in path or '/target/' in path or '.min.' in name:
        return True
    return False


def head_batch(paths):
    proc = subprocess.Popen(['git', '-C', ROOT, 'cat-file', '--batch'], stdin=subprocess.PIPE, stdout=subprocess.PIPE)
    res = {}
    for p in paths:
        proc.stdin.write(('HEAD:' + p + '\n').encode('utf-8'))
        proc.stdin.flush()
        header = proc.stdout.readline().decode('utf-8', 'replace').rstrip('\n')
        if header.endswith('missing') or header.endswith('ambiguous'):
            res[p] = None
            continue
        size = int(header.split()[-1])
        body = proc.stdout.read(size)
        proc.stdout.read(1)
        res[p] = body
    proc.stdin.close()
    proc.wait()
    return res


def log(*a):
    print(*a, file=sys.stderr, flush=True)


def lost_entries():
    out = []
    for d in os.listdir(LOST):
        dp = os.path.join(LOST, d)
        mp = os.path.join(dp, '.lost.json')
        if not d[:1].isdigit() or not os.path.isfile(mp):
            continue
        ts = int(d.split('-')[0])
        when = datetime.fromtimestamp(ts / 1000)
        if when < SINCE:
            continue
        meta = json.load(open(mp, encoding='utf-8'))
        files = [f for f in os.listdir(dp) if f != '.lost.json']
        name = meta.get('name') if meta.get('name') in files else (files[0] if files else None)
        out.append({'dir': d, 'ts': ts, 'when': when.isoformat(timespec='minutes'), 'path': meta['path'],
                    'origin': meta.get('origin'), 'file': os.path.join(dp, name) if name else None})
    return out


def main():
    gen_dirs = glob.glob(os.path.join(ROOT, '.🧬semio', '🦑*', '🎫*', '🎆*26', '🌙*12', '☀*21', 'REPO-AS-SINGLE*'))
    if len(gen_dirs) != 1:
        sys.exit('ticket folder not unique: %r' % gen_dirs)
    out_dir = os.path.join(gen_dirs[0], '🗑️generated')
    os.makedirs(out_dir, exist_ok=True)
    t0 = time.time()

    entries = lost_entries()
    by_path = {}
    for e in entries:
        by_path.setdefault(e['path'], []).append(e)
    for lst in by_path.values():
        lst.sort(key=lambda e: e['ts'])
    head = head_batch(sorted(by_path))

    stats = {'entries': len(entries), 'skipped_path_or_unreadable': 0, 'identical_to_live': 0, 'remaining': 0, 'live_absent': 0}
    work = []
    for e in entries:
        if skip_lost_path(e['path']) or e['file'] is None:
            stats['skipped_path_or_unreadable'] += 1
            continue
        lost = read(e['file'])
        if lost is None:
            stats['skipped_path_or_unreadable'] += 1
            continue
        live_p = os.path.join(ROOT, e['path'])
        live = read(live_p) if os.path.isfile(live_p) else None
        if live is not None and live == lost:
            stats['identical_to_live'] += 1
            continue
        stats['remaining'] += 1
        if live is None:
            stats['live_absent'] += 1
        later = [x for x in by_path[e['path']] if x['ts'] > e['ts']]
        later_row = None
        if later:
            lt = later[-1]
            later_row = {'dir': lt['dir'], 'identical': read(lt['file']) == lost if lt['file'] else None}
        hb = head.get(e['path'])
        ext = os.path.splitext(e['path'])[1]
        lost_defs = defs(ext, lost.decode('utf-8', 'replace'))
        work.append({'e': e, 'lost': lost, 'live': live, 'hb': hb, 'later': later_row, 'ext': ext, 'lost_defs': lost_defs})
    log('lost phase', round(time.time() - t0, 1), stats)

    wanted = {name for w in work for _, name, _ in w['lost_defs']}
    single = {n for n in wanted if TOKEN.fullmatch(n)}
    anchors = {}
    for n in wanted - single:
        toks = TOKEN.findall(n)
        if toks:
            anchors.setdefault(max(toks, key=len), []).append(n)
    tree_def_hits = set()
    refs = {}
    n_files = 0
    for rel, ext in tree_files():
        p = os.path.join(ROOT, rel)
        if not small(p):
            continue
        n_files += 1
        text = read(p).decode('utf-8', 'replace')
        for kind, name, _ in defs(ext, text):
            if name in wanted:
                tree_def_hits.add(name)
        for i, line in enumerate(text.splitlines(), 1):
            for tok in TOKEN.findall(line):
                if tok in single:
                    refs.setdefault(tok, []).append((rel, i))
                for n in anchors.get(tok, ()):
                    if n in line:
                        refs.setdefault(n, []).append((rel, i))
    log('tree phase', n_files, round(time.time() - t0, 1))

    rows = []
    for w in work:
        e = w['e']
        cands = []
        seen = set()
        for kind, name, line in w['lost_defs']:
            if name in tree_def_hits or (kind, name) in seen:
                continue
            seen.add((kind, name))
            sites = refs.get(name, [])
            cands.append({'kind': kind, 'name': name, 'line': line, 'refs': len(sites),
                          'ref_sites': ['%s:%d' % s for s in sites[:3]]})
        rows.append({'dir': e['dir'], 'when': e['when'], 'origin': e['origin'], 'path': e['path'],
                     'status': 'LIVE_ABSENT' if w['live'] is None else 'DIFFERS', 'lost_file': e['file'],
                     'lost_bytes': len(w['lost']), 'live_bytes': len(w['live']) if w['live'] is not None else None,
                     'lost_equals_head': w['hb'] == w['lost'] if w['hb'] is not None else None,
                     'later': w['later'], 'candidates': cands})

    result = {'stats': stats, 'tree_files': n_files, 'rows': rows}
    with open(os.path.join(out_dir, 'candidates.json'), 'w', encoding='utf-8') as fh:
        json.dump(result, fh, ensure_ascii=False, indent=1)
    log('done', round(time.time() - t0, 1), 'rows with candidates:', sum(1 for r in rows if r['candidates']))


if __name__ == '__main__':
    main()
