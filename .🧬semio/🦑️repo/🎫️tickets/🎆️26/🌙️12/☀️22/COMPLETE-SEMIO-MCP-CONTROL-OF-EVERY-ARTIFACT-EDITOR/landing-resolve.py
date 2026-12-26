#!/usr/bin/env python3
"""🪡️ Resolves the by-hand files of the landing by the rules of live-tree/landing-resolve.json: python3 landing-resolve.py. A rule holds for every conflict of a file or stands per conflict; what does not conflict stays from both sides. theirs, ours: that side. both: ours, then the lines theirs added. functions: ours closed by its missing brackets, then theirs. "our file", "their file": the whole text. "their file, our arguments": their text with our argument declarations for commands theirs leaves undeclared, each before the interactive job line of its command. {"their file, with": [[old, new]]}: their text with single additions of ours. A file whose number of conflicts no longer fits its rule is refused, so that a new version is looked at again. Results in 🗑️generated/live-tree/resolved; nothing else is written."""
import json, os, pickle, re, shutil, subprocess, sys
T = os.path.dirname(os.path.realpath(__file__)); G = T + '/🗑️generated/live-tree'; os.chdir('/Users/ueli/Documents/semio'); N = '.cache/native-mcp/live-next/'; OUT = G + '/resolved'; RUSTC = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc')
rules = json.load(open(T + '/live-tree/landing-resolve.json', encoding='utf8')); stage = {r[7]: r for r in (l.rstrip('\n').split('\t') for l in open(G + '/stage-full.tsv', encoding='utf8'))}; hand = [l.rstrip('\n').split('\t')[4] for l in open(T + '/live-tree/landing-plan.tsv', encoding='utf8') if l.startswith('hand\t')]
read = lambda p: open(p, encoding='utf8').read(); JOURNAL = pickle.load(open(G + '/journal.pickle', 'rb'))['entries']
def again(p):
    """🔁️ An older text announced once more, of which ours holds every line in order."""
    v = sorted(JOURNAL.get(p, [])); same = [x for x in v if x[2] == v[-1][2]] if v else []; blob = f'/Volumes/semio-store/v1/blobs/{v[-1][2][:2]}/{v[-1][2]}' if v and v[-1][2] else ''
    if len(same) < 2 or int(same[0][0].split('-')[0]) / 1000 > os.path.getmtime(N + p) or not os.path.isfile(blob): return False
    mine = iter(read(N + p).split('\n')); return all(any(l == m for m in mine) for l in read(blob).split('\n') if l.strip())
bad = 0; shutil.rmtree(OUT, ignore_errors=True)
def side(rule, o, b, t):
    news = lambda x: [l for l in x if l not in b]
    if rule == 'theirs': return t
    if rule == 'ours': return o
    if rule == 'both': return o + [l for l in news(t) if l not in o]
    if rule == 'ours new, then theirs': return news(o) + t
    if rule == 'functions':
        code = re.sub(r'"(?:[^"\\]|\\.)*"|\'[{}]\'|//[^\n]*', '', '\n'.join(o)); depth = code.count('{') - code.count('}'); first = next(l for l in o if re.match(r'\s*(pub |async |fn )', l)); pad = len(first) - len(first.lstrip()); return o + [' ' * (pad + 4 * k) + '}' for k in range(depth - 1, -1, -1)] + ([] if t and not t[0].strip() else ['']) + t
    if rule == 'columns':
        names = re.findall(r'"([^"]+)"', o[0]); names += [x for x in re.findall(r'"([^"]+)"', t[0]) if x not in names]; return [re.sub(r'; \d+\] = \[.*\];', lambda _: f'; {len(names)}] = [' + ', '.join(f'"{x}"' for x in names) + '];', o[0])]
    raise SystemExit(f'unknown rule {rule}')
for p in hand:
    rule = next((v for k, v in rules.items() if k in p), None)
    if rule is None and again(p): rule = 'our file'; print('announced again, ours holds it', p[-90:])
    if rule is None: bad += 1; print('NO RULE', p); continue
    if rule == 'our file': text = read(N + p)
    elif rule == 'their file': d = stage[p][4]; text = read(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}')
    elif isinstance(rule, dict):
        d = stage[p][4]; text = read(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}')
        for old, new in rule['their file, with']:
            if text.count(old) != 1: bad += 1; print('REPLACEMENT DOES NOT FIT', p, old[:80]); continue
            text = text.replace(old, new)
    elif rule == 'their file, our arguments':
        d = stage[p][4]; lines, ours = read(f'/Volumes/semio-store/v1/blobs/{d[:2]}/{d}').split('\n'), read(N + p).split('\n'); one = re.compile(r'\s*\.(?:action|command)_args\("([\w.-]+)", .*\)$'); how = lambda ls, i: next((m.group(1) for l in ls if (m := re.match(r'\s*\.(\w+)\(.*?"%s"' % re.escape(i), l)) and not re.search('_args|describe|interactive_job|destructive|audience|use_when|keybinding', m.group(1))), None)
        for l in ours:
            if not (m := one.match(l)) or l in lines: continue
            i = m.group(1); job = next((k for k, x in enumerate(lines) if f'.action_interactive_job("{i}"' in x), None)
            if any(re.search(r'_args\("%s"' % re.escape(i), x) for x in lines): print('live declares its own', i); continue
            if job is None or how(lines, i) != how(ours, i): bad += 1; print('NO PLACE FOR', i, how(ours, i), how(lines, i)); continue
            lines.insert(job, l)
        text = '\n'.join(lines)
    else:
        out, at, hunk, n = [], None, {}, 0
        for l in read(f'{G}/stage/conflicts/{p}').split('\n'):
            if l.startswith('<<<<<<< '): at, hunk = 'o', {'o': [], 'b': [], 't': []}
            elif at and l.startswith('||||||| '): at = 'b'
            elif at and l == '=======': at = 't'
            elif at and l.startswith('>>>>>>> '): r = rule if isinstance(rule, str) else rule[n] if n < len(rule) else None; n += 1; out += side(r, hunk['o'], hunk['b'], hunk['t']) if r else ['CONFLICT WITHOUT RULE']; at = None
            elif at: hunk[at].append(l)
            else: out.append(l)
        if isinstance(rule, list) and n != len(rule): bad += 1; print(f'RULE FOR {len(rule)} CONFLICTS, NOW {n}:', p); continue
        text = '\n'.join(out)
    f = f'{OUT}/{p}'; os.makedirs(os.path.dirname(f), exist_ok=True); open(f, 'w', encoding='utf8').write(text)
    if p.endswith('.rs'):
        e = subprocess.run([RUSTC, '--edition', '2021', '-Zparse-crate-root-only', f], capture_output=True, text=True).stderr
        if 'error' in e: bad += 1; print('DOES NOT PARSE', p, e[:600])
    elif p.endswith('.json'): json.loads(text)
    twice = [l for l in set(text.split('\n')) if re.match(r'\s*(pub )?(async )?fn \w|\s*\.action_args\("|^[\w-]+ = ', l) and text.split('\n').count(l) > 1]
    if twice and p.endswith(('.rs', '.toml')): print('twice', p[-70:], [x.strip()[:90] for x in twice[:4]])
print(len(hand), 'files,', bad, 'open'); sys.exit(bool(bad))
