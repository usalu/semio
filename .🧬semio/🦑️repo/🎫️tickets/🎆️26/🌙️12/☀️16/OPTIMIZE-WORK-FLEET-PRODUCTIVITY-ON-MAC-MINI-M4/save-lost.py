"""🛟️ Copies the rounds that peers set aside under `.cache/f/lost` to this machine, read-only through the gate verb `lost`: the list first, then the rounds since 19 December, then the older ones, oldest first. Bytes are kept once per digest; a file the gate does not deliver is listed. With `--entries` it also copies the older children that are no rounds (`<hlc>` folders without a manifest, `index-` copies, jsonl files; ops `entries`, `tree`, `fetch` of gate 38): the index `<origin>.entries.json` names every file with its digest, the bytes go to the same `bytes/` folder, and what the gate does not deliver is listed in `<origin>.entries.missing.json`. Usage: `save-lost.py [--entries] [--only-entries] <origin>...`; `SAVE_LOST_LOCAL=<mesh dir>:<entry dir>` asks a gate on this machine instead of a peer, `SAVE_LOST_OUT` and `SAVE_LOST_BLOBS` move the target folders (tests)."""
import base64, datetime, hashlib, json, os, re, shutil, subprocess, sys, time
S = '/private/tmp/claude-501/s/987926394926/scratchpad/'
OUT, BLOBS = os.environ.get('SAVE_LOST_OUT', '/Users/ueli/.local/share/semio/lost-rounds-2026-12-20/'), os.environ.get('SAVE_LOST_BLOBS', '/Users/Shared/semio-store/v1/blobs/')
LOCAL = os.environ.get('SAVE_LOST_LOCAL')
FLAGS = [a for a in sys.argv[1:] if a.startswith('--')]
ORIGINS = [a for a in sys.argv[1:] if not a.startswith('--')]
SINCE = datetime.datetime(2026, 12, 19).timestamp() * 1000
def call(o, request, waits=(0, 5, 20, 60, 120)):
    for wait in waits:
        time.sleep(wait)
        if LOCAL:
            mesh, entry = LOCAL.split(':', 1)
            r = subprocess.run(['node', mesh + '/mesh.mjs', 'gate', 'local'], input=json.dumps(request), capture_output=True, text=True, env={**os.environ, 'SEMIO_FLEET_MESH_DIR': mesh, 'SEMIO_FLEET_ENTRY_DIR': entry, 'SSH_ORIGINAL_COMMAND': 'lost'})
            try: a = json.loads(r.stdout.strip().splitlines()[-1])
            except (ValueError, IndexError): a = None
        else:
            r = subprocess.run([S + 'mc.sh', o, 'lost', json.dumps(request)], capture_output=True, text=True, env={**os.environ, 'CAP': '90000000'})
            try: a = json.loads(re.sub(r'[\x00-\x1f]', '', r.stdout))['answer']
            except (ValueError, KeyError): a = None
        if a and a.get('ok') is True: return a['result']
    return None
def free(): return shutil.disk_usage('/System/Volumes/Data').free / 1e9
os.makedirs(OUT + 'bytes', exist_ok=True)
def have(sha): return os.path.exists(OUT + 'bytes/' + sha)
def keep(sha, data):
    if hashlib.sha256(data).hexdigest() != sha: return False
    part = OUT + 'bytes/' + sha + '.part'; open(part, 'wb').write(data); os.replace(part, OUT + 'bytes/' + sha); return True
def pages(o, op, key, waits):
    rows, after = [], None
    while True:
        page = call(o, {'op': op, 'limit': 200, **({'after': after} if after else {})}, waits)
        if page is None: return rows, False
        rows += page[key]; after = page.get('next')
        if not after: return rows, True
def save_entries(o):
    entries, whole = pages(o, 'entries', 'rows', (0,))
    if not whole and not entries: print(time.strftime('%H:%M:%S'), o, 'entries: the gate does not answer the op (it needs gate 38)', flush=True); return
    index, missing, work = {}, [], []
    try: index = json.load(open(OUT + o + '.entries.index.json'))
    except (OSError, ValueError): pass
    for e in entries:
        if e['kind'] == 'f': work.append((e['entry'], '', e.get('bytes'), e.get('writtenMs')))
        elif e['kind'] == 'd':
            tree = call(o, {'op': 'tree', 'entry': e['entry']}, (0, 5, 20))
            if tree is None or tree.get('error'): missing.append({'entry': e['entry'], 'path': '', 'why': (tree or {}).get('error') or 'tree not delivered'}); continue
            if tree.get('truncated'): missing.append({'entry': e['entry'], 'path': '', 'why': 'tree cut at a bound of the gate'})
            for f in tree['rows']:
                if f['kind'] == 'f': work.append((e['entry'], f['path'], f.get('bytes'), f.get('mtimeMs')))
                else: missing.append({'entry': e['entry'], 'path': f['path'], 'why': 'link' if f['kind'] == 'l' else 'not a plain file'})
        else: missing.append({'entry': e['entry'], 'path': '', 'why': {'l': 'link', 'o': 'not a plain file'}.get(e['kind'], e['kind'])})
    groups, size, group = [], 0, []
    for entry, path, nbytes, mtime in work:
        known = index.get(entry + '\0' + path)
        if known and known['bytes'] == nbytes and known['mtimeMs'] == mtime and have(known['sha256']): continue
        if (nbytes or 0) > 1048576: missing.append({'entry': entry, 'path': path, 'why': 'over 1 MB'}); continue
        if group and (size + (nbytes or 0) > 2500000 or len(group) >= 60): groups.append(group); group, size = [], 0
        group.append((entry, path, nbytes, mtime)); size += nbytes or 0
    if group: groups.append(group)
    for group in groups:
        if free() < 35: print('STOP: less than 35 GB free on this machine', flush=True); sys.exit(1)
        result = call(o, {'op': 'fetch', 'files': [{'entry': g[0], 'path': g[1]} for g in group]})
        answered = {(x.get('entry'), x.get('path')): x for x in (result or {}).get('rows', [])}
        for entry, path, nbytes, mtime in group:
            x = answered.get((entry, path)) or {}; data = x.get('base64')
            if data is None: missing.append({'entry': entry, 'path': path, 'why': str(x.get('error') or 'not delivered')}); continue
            raw = base64.b64decode(data); sha = hashlib.sha256(raw).hexdigest()
            if sha != x.get('sha256') or not keep(sha, raw): missing.append({'entry': entry, 'path': path, 'why': 'digest differs'}); continue
            index[entry + '\0' + path] = {'entry': entry, 'path': path, 'bytes': len(raw), 'mtimeMs': mtime, 'sha256': sha}
    json.dump(index, open(OUT + o + '.entries.index.json', 'w'), ensure_ascii=False, indent=1)
    json.dump(entries, open(OUT + o + '.entries.json', 'w'), ensure_ascii=False, indent=1)
    json.dump(missing, open(OUT + o + '.entries.missing.json', 'w'), ensure_ascii=False, indent=1)
    print(time.strftime('%H:%M:%S'), o, 'entries', len(entries), 'list complete', whole, '| files saved', sum(bool(v) and have(v['sha256']) for v in index.values()), 'of', len(work), '| missing', len(missing), {w: sum(m['why'] == w for m in missing) for w in {m['why'] for m in missing}}, '| free GB', round(free()), flush=True)
for o in ORIGINS:
    if '--entries' in FLAGS or '--only-entries' in FLAGS: save_entries(o)
    if '--only-entries' in FLAGS: continue
    rows, after, whole = [], None, True
    while True:
        page = call(o, {'op': 'list', 'limit': 200, **({'after': after} if after else {})})
        if page is None: whole = False; break
        rows += page['rows']; after = page.get('next')
        if not after: break
    json.dump(rows, open(OUT + o + '.json', 'w'), ensure_ascii=False, indent=1)
    rows.sort(key=lambda r: ((r.get('writtenMs') or 0) < SINCE, r.get('writtenMs') or 0))
    recent = sum((r.get('writtenMs') or 0) >= SINCE for r in rows)
    print(time.strftime('%H:%M:%S'), o, 'rounds', len(rows), 'since 19 Dec', recent, 'list complete', whole, 'MB', round(sum(r.get('bytes') or 0 for r in rows) / 1e6), flush=True)
    failed, groups, size, group = [], [], 0, []
    for r in rows:
        sha = r.get('sha256')
        if not sha: failed.append((r, 'no digest in the manifest')); continue
        if have(sha): continue
        blob = BLOBS + sha[:2] + '/' + sha
        if os.path.isfile(blob) and keep(sha, open(blob, 'rb').read()): continue
        if (r.get('bytes') or 0) > 1048576: failed.append((r, 'over 1 MB')); continue
        if group and (size + r['bytes'] > 2500000 or len(group) >= 60): groups.append(group); group, size = [], 0
        group.append(r); size += r['bytes']
    if group: groups.append(group)
    for group in groups:
        if free() < 35: print('STOP: less than 35 GB free on this machine', flush=True); sys.exit(1)
        result = call(o, {'op': 'read', 'rounds': [r['round'] for r in group]})
        answered = {x.get('round'): x for x in (result or {}).get('rows', [])}
        for r in group:
            x = answered.get(r['round']) or {}; data = x.get('base64')
            if data is None or not keep(r['sha256'], base64.b64decode(data)): failed.append((r, str(x.get('error') or 'not delivered')))
    json.dump([{**r, 'why': why} for r, why in failed], open(OUT + o + '.missing.json', 'w'), ensure_ascii=False, indent=1)
    saved = sum(bool(r.get('sha256')) and have(r['sha256']) for r in rows)
    print(time.strftime('%H:%M:%S'), o, 'saved', saved, 'of', len(rows), '| since 19 Dec', sum(bool(r.get('sha256')) and have(r['sha256']) and (r.get('writtenMs') or 0) >= SINCE for r in rows), 'of', recent, '| missing', len(failed), {w: sum(x == w for _, x in failed) for w in {x for _, x in failed}}, '| free GB', round(free()), flush=True)
