"""Read-only: for every differing source of an overlay proof, (1) does the overlay hold the version the journals name as live when the step began, (2) is the newer version entered after that, (3) do the dep files of the run name the file."""
import glob, hashlib, json, os, re, sys, time
proof, build_log, started = sys.argv[1], sys.argv[2], float(os.path.getmtime(sys.argv[3]))
live = '/Users/ueli/Documents/semio'
text = open(proof, encoding='utf8').read()
overlay = re.search(r'overlay (/[^;]+);', text).group(1)
files = sorted(set(re.findall(r'^  source differs: (.+)$', text, re.M)))
events = {f: [] for f in files}
for segment in glob.glob('/Users/Shared/semio-store/v1/origins/*/segments/*.jsonl'):
    for line in open(segment, encoding='utf8', errors='replace'):
        for f in files:
            if f in line:
                try: e = json.loads(line)
                except ValueError: continue
                if e.get('path') == f and e.get('operation') == 'put':
                    events[f].append((int(e['hlc'].split('-')[0]), e['sha256'], e['hlc'].split('-', 2)[2]))
deps = set()
for line in open(build_log, encoding='utf8', errors='replace'):
    if '"compiler-artifact"' not in line: continue
    try: row = json.loads(line[line.index('{'):])
    except ValueError: continue
    for name in row.get('filenames', []) + ([row['executable']] if row.get('executable') else []):
        stem = os.path.splitext(name)[0]
        folder, base = os.path.split(stem)
        for d in (stem + '.d', os.path.join(folder, base.removeprefix('lib') + '.d')):
            if os.path.exists(d): deps.add(d)
names = set()
for d in deps:
    for word in re.split(r'(?<!\\)\s+', open(d, encoding='utf8', errors='replace').read()):
        word = word.rstrip(':').replace('\\ ', ' ')
        if '/' in word: names.add('/' + os.path.normpath(word).lstrip('/'))
clock = lambda ms: time.strftime('%H:%M:%S', time.localtime(ms / 1000))
print(f'step began {clock(started * 1000)}; dep files read {len(deps)}')
for f in files:
    held = hashlib.sha256(open(os.path.join(overlay, f), 'rb').read()).hexdigest() if os.path.exists(os.path.join(overlay, f)) else None
    rows = sorted(events[f])
    before = [r for r in rows if r[0] <= started * 1000]
    after = [r for r in rows if r[0] > started * 1000]
    one = bool(before) and before[-1][1] == held
    two = bool(after)
    module = f.rsplit('/', 1)[0]
    used = any(n.endswith('/' + f) for n in names)
    print(f'{f}\n  1 overlay {str(held)[:12]} is the version live at the start: {one}' + (f' (entered {clock(before[-1][0])} by {before[-1][2]}, {before[-1][1][:12]})' if before else ' (no journal entry)'))
    print(f'  2 newer version entered after the start: {two}' + (f' ({clock(after[0][0])} by {after[0][2]})' if two else ''))
    print(f'  3 named by a dep file of the run: {used}')
