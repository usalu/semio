#!/bin/bash
# 🧪️ Builds the snapshot for the next round and checks it statically: bash prepare-round.sh [label]; with a label it then sends the check of semio-os-mcp. Live, then the published files the replica still queues, then our edits merged with newer versions, then the fixes of fixes-manual.json, then a matching Cargo.lock. Prints findings that the compiling build copy does not have; nothing is written into live.
cd /Users/ueli/Documents/semio || exit 1
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/live-tree"; S="$PWD/.cache/live-tree/src"; export CHECK_TREE=; unset CHECK_TREE
python3 "$T/journal-index.py" > "$G/behind.tsv" 2> "$G/index.log"; tail -n 2 "$G/index.log"
touch "$G/round.began"
python3 "$T/live-snapshot.py" || exit 1
python3 "$T/apply-waiting.py" snapshot; python3 "$T/merge-own.py"
python3 - "$T" <<'P'
import hashlib, json, os, sys
T = sys.argv[1]; G = T + '/🗑️generated/live-tree'; S = '.cache/live-tree/src/'; fixes = {}
for l in open(G + '/own-merge.tsv', encoding='utf8'):
    state, _, origin, _, p = l.rstrip('\n').split('\t')
    if state in ('merges', 'newest has ours'):
        d = open(f"{G}/own-merge/{hashlib.sha256(p.encode()).hexdigest()[:10]}", 'rb').read(); open(S + p, 'wb').write(d); fixes[p] = 'merged with ' + origin
for f in json.load(open(T + '/fixes-manual.json', encoding='utf8')):
    if 'peer' in f:
        base = f"{G}/peer/{f['peer']}/"
        for r, _, names in os.walk(base + f['path']):
            for n in names:
                p = f'{r}/{n}'[len(base):]; os.makedirs(os.path.dirname(S + p), exist_ok=True); open(S + p, 'wb').write(open(base + p, 'rb').read()); fixes[p] = f['why']
        continue
    s = open(S + f['path'], encoding='utf8').read()
    if f['new'] in s and f['old'] not in s: print('already fixed by its author:', f['path'][-80:]); continue
    if s.count(f['old']) != 1: print('FIX NO LONGER FITS', f['path']); continue
    open(S + f['path'], 'w', encoding='utf8').write(s.replace(f['old'], f['new'])); fixes[f['path']] = f['why']
json.dump(fixes, open(G + '/fixes.json', 'w'), ensure_ascii=False, indent=1); print(len(fixes), 'fixes in the snapshot')
P
export CHECK_TREE="$S"
python3 "$T/live-manifests.py" 2>&1 | cut -c1-260
python3 "$T/live-lock.py" . --fix "$S/Cargo.lock.new" 2>&1 | grep -v manifests | cut -c1-260 && mv "$S/Cargo.lock.new" "$S/Cargo.lock"
bash "$T/fill-mounts.sh" "$S"
find 🧰️framework ✏️s 🌎️hub Cargo.toml -type f -newer "$G/round.began" -not -path '*/node_modules/*' -not -path '*/target/*' -not -name Cargo.lock > "$G/late.txt"
python3 - "$G" "$S" <<'P'
import json, os, shutil, sys
G, S = sys.argv[1:]; fixes = json.load(open(G + '/fixes.json', encoding='utf8')); copied = 0
for p in open(G + '/late.txt', encoding='utf8').read().splitlines():
    if p in fixes or not os.path.exists(p): continue
    os.makedirs(os.path.dirname(f'{S}/{p}') or S, exist_ok=True); shutil.copyfile(p, f'{S}/{p}'); copied += 1
print(copied, 'files that changed in live meanwhile taken over')
P
python3 "$T/live-lock.py" . --fix "$S/Cargo.lock.new" > "$G/late-lock.log" 2>&1 && mv "$S/Cargo.lock.new" "$S/Cargo.lock"
python3 "$T/array-lengths.py" | sed 's/^/ARRAY /'
python3 "$T/live-uses.py" semio-os-mcp > "$G/round.tsv" 2>/dev/null; comm -23 <(sort -u "$G/round.tsv") <(sort -u "$G/umc.tsv") | grep -v "semio_framework_job::" | cut -c1-300 | sed 's/^/USES /'
echo "prepared $(date +%H:%M:%S)"
[ -n "$1" ] || exit 0
unset CHECK_TREE
exec python3 "$T/carried-check.py" "$1" . semio-os-mcp --workers=any,g1-m13,any,g1-m11,any,g1-m21,any,g1-m02,any,g1-m07,any,g1-m15
