"""🔎️ Lists overwrites of the last hours whose winner lacks lines that the replaced version of another origin had added, judged against the current fleet head."""
import collections, glob, json, os, sys, time
S = '/Users/Shared/semio-store/v1/'
now = time.time() * 1000
hours = float(sys.argv[1]) if len(sys.argv) > 1 else 24
by = collections.defaultdict(list)
for p in glob.glob(S + 'origins/*/segments/*.jsonl'):
    if now - os.path.getmtime(p) * 1000 > 120 * 3600e3:
        continue
    for l in open(p, errors='replace'):
        if '"path": ".git/' in l:
            continue
        try:
            d = json.loads(l)
        except ValueError:
            continue
        a = d['hlc'].split('-', 2)
        by[d['path']].append((int(a[0]), int(a[1]), a[2], d['operation'], d.get('sha256'), d.get('base')))
def lines(sha):
    try:
        b = open(S + 'blobs/' + sha[:2] + '/' + sha, 'rb').read(2_000_000)
        return collections.Counter(x.strip() for x in b.decode().splitlines() if len(x.strip()) > 8)
    except (OSError, UnicodeDecodeError, TypeError):
        return None
rows = []
for path, e in by.items():
    e.sort()
    head = e[-1]
    if head[3] != 'put' or path.endswith('Cargo.lock') or '/🚧️blockers/' in path:
        continue
    for i in range(1, len(e)):
        x, prev = e[i], e[i - 1]
        if now - x[0] > hours * 3600e3 or x[3] != 'put' or prev[3] != 'put' or x[2] == prev[2] or x[4] == prev[4] or prev[2] == 'g1-m04' and not prev[5]:
            continue
        if x[5] == prev[4] and not any(y[4] == x[4] for y in e[:i - 1]):
            continue
        parent = prev[5] or next((y[4] for y in reversed(e[:i - 1]) if y[3] == 'put' and y[4] != prev[4]), None)
        P, A, H = lines(prev[4]), lines(parent) if parent else collections.Counter(), lines(head[4])
        if None in (P, A, H):
            continue
        gone = [k for k in (P - A) if k not in H]
        added = sum((P - A).values())
        if gone and added:
            rows.append((len(gone), added, time.strftime('%d %H:%M', time.localtime(x[0] / 1000)), x[2], 'blind' if not x[5] else 'based', prev[2], prev[4], head[4], path))
rows.sort(key=lambda r: -r[0] / r[1])
seen, out = set(), []
for r in rows:
    if (r[6], r[8]) not in seen:
        seen.add((r[6], r[8])); out.append(r)
json.dump(out, open('/private/tmp/claude-501/s/987926394926/scratchpad/lostlines.json', 'w'), ensure_ascii=False)
full = [r for r in out if r[0] == r[1]]
print('candidates', len(out), 'of which every added line is gone', len(full), collections.Counter(r[3] for r in full).most_common())
code = [r for r in out if not r[8].endswith('.md') and r[0] / r[1] > .5]
print('code files with more than half of the added lines gone', len(code))
for r in code[:70]:
    print(f'{r[0]}/{r[1]}', *r[2:6], r[6][:8], r[7][:8], r[8][-110:])
