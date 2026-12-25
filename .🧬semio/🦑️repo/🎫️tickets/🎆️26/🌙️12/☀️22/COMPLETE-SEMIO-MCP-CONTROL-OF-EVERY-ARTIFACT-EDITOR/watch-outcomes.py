"""👁️‍🗨️ Prints failed crates, test suites and ended builds of all ticket logs, and stalls without a compiled crate: python3 -u watch-outcomes.py"""
import glob, os, re, time
T = os.path.dirname(os.path.abspath(__file__)); seen = {}; heads = {}; start = last = time.time(); quiet = False
while True:
    for f in glob.glob(T + '/🗑️generated/**/*.log', recursive=True):
        try: s = os.stat(f)
        except OSError: continue
        if s.st_mtime < start - 5: continue
        if re.search(r'security-tests-\w|generated/(fleet|live-tree)/', f): continue
        old = seen.get(f, 0 if s.st_birthtime > start - 5 else s.st_size)
        with open(f, 'rb') as h: begin = h.read(400)
        if s.st_size < old or not begin.startswith(heads.get(f, b'')[:len(begin)]): old = 0
        heads[f] = begin
        seen[f] = s.st_size
        if s.st_size == old: continue
        with open(f, 'rb') as h: h.seek(old); d = h.read().decode('utf8', 'replace')
        if re.search(r'^\s+(?:Compiling|Checking) ', d, re.M): last = time.time(); quiet = False
        planned = {n.replace('_', '-') for n in re.findall(r'final link of (\S+) left for its own run', d)}; bad = sorted(b for b in set(re.findall(r'could not compile `[^`]*`', d)) if b.split('`')[1].replace('_', '-') not in planned); red = len(re.findall(r'^test result: FAILED', d, re.M)); ok = len(re.findall(r'^test result: ok', d, re.M)); ran = sum(int(n) for n in re.findall(r'^test result: \w+\. (\d+) passed', d, re.M))
        rest = [l[:200] for l in d.split('\n') if re.search(r'^exit \d|error: stopped|Finished `|warden\] cancelled (rustc|cargo)', l)]
        if bad or red or rest: print(os.path.basename(f), '|', ' '.join(bad)[:500], f'suites ok={ok} failed={red} tests run={ran}', '|', ' ; '.join(rest)[:400])
    if time.time() - last > 900 and not quiet: quiet = True; print('NO CRATE COMPILED FOR 15 MIN')
    time.sleep(15)
