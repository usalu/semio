#!/usr/bin/env python3
"""📇️ Every command registered in one tree against others, so that no side loses one: python3 view-commands.py <tree> <other tree>… . Per editor: declared actions and commands (ids; from the manifest and from the command table), whether they are described in EN and DE, their declared arguments, the arguments their bridge reads and the names their dispatch handles. Writes live-tree/view-commands.md and .json: 1. commands a tree has and the first lacks, 2. commands declared but not handled, 3. commands with arguments the bridge reads and nobody declares, those new against the last tree first. Reads sources only; reuses action-audit.py."""
import json, os, re, sys
T = os.path.dirname(os.path.realpath(__file__)); M = {'__name__': 'audit'}; src = open(T + '/action-audit.py', encoding='utf8').read().rstrip(); assert src.endswith('main()'); exec(compile(src[:-len('main()')], 'action-audit.py', 'exec'), M)
rows_of = re.compile(r'"([A-Za-z][\w.-]*)"\s*(?:as\s*"[^"]*"\s*)?=>'); table = re.compile(r'"([a-z][\w.-]*)"\s+as\s+"[^"]*"\s*=>')
tuples = re.compile(r'\(\s*"([a-z][\w.-]*)"\s*,\s*(?=(?:LocalizedLabel|"|\["))')
def listed(sources):
    """📋️ Declarations written as rows of a table: ("id", "English", "Deutsch", ActionKind…, arguments)."""
    out = {}
    for p, t in sources.items():
        for m in tuples.finditer(t):
            body = t[m.start():M['balanced'](t, m.start())]
            if len(body) > 3000 or 'ActionKind::' not in body and body.count('", "') < 2: continue
            out[m.group(1)] = (f"{p}:{t.count(chr(10), 0, m.start()) + 1}", set(re.findall(r'ActionArgDef::(?!shared)\w+\(\s*"(\w+)"', body)) | {x.split('.')[0] for x in re.findall(r'ActionArgDef::shared\(\s*"([\w.]+)"', body)})
    return out
def helped(sources):
    """🧰️ Arguments declared through functions of the plugin (`number_arg("mass", …)`, `size(…)`, `keys()`) or a local variable, per command."""
    direct = lambda b: set(re.findall(r'ActionArgDef::(?!shared)\w+\(\s*"(\w+)"', b)) | {x.split('.')[0] for x in re.findall(r'ActionArgDef::shared\(\s*"([\w.]+)"', b)}
    named, whole, out = set(), {}, {}
    for t in sources.values():
        for m in re.finditer(r'\bfn\s+(\w+)\s*(?:<[^>]*>)?\(([^{;]*?)\)\s*->\s*[^{;]*ActionArgDef[^{;]*\{', t):
            if re.match(r"\s*(?:mut\s+)?\w+\s*:\s*(?:&\s*(?:'static\s+)?str|impl )", m.group(2)): named.add(m.group(1))
            whole.setdefault(m.group(1), set()).update(direct(b := t[m.end() - 1:M['balanced'](t, m.end() - 1)])); whole[m.group(1)] |= {k for n, k in re.findall(r'\b(\w+)\(\s*"(\w+)"', b) if n in named}
    def ids(body, t):
        got = direct(body) | {k for n, k in re.findall(r'(?<![\w.])(\w+)\(\s*"(\w+)"', body) if n in named}
        for n in set(re.findall(r'(?<![\w.:"])([a-z_]\w*)\b', re.sub(r'"(?:[^"\\]|\\.)*"', '""', body))):
            got |= whole.get(n, set())
            for d in re.finditer(r'\blet\s+(?:mut\s+)?%s\b[^=;]*=' % n, t): b = t[d.end():t.find(';', d.end())]; got |= direct(b) | {k for x, k in re.findall(r'(?<![\w.])(\w+)\(\s*"(\w+)"', b) if x in named}
        return got
    for t in sources.values():
        for m in re.finditer(r'\.(?:action|command)_args\(\s*"([\w.-]+)"', t): out.setdefault(m.group(1), set()).update(ids(t[m.end():M['balanced'](t, t.index('(', m.start()))], t))
        for m in re.finditer(r'(?:ActionDefinition|CommandDefinition)::\w+\(\s*"([\w.-]+)"', t): out.setdefault(m.group(1), set()).update(ids(t[m.end():M['balanced'](t, t.index('(', m.start()))], t))
    return out
def tree(root):
    os.chdir(root); out = {}
    for label, descriptor, own, shared in M['editors']('.'):
        local, _ = M['scan'](own); whole, _ = M['scan']({**shared, **own}); keys = M['read_keys'](own); handled = {x for t in own.values() for x in rows_of.findall(t)}; ids = {}; tab = listed(own); help_ = helped({**shared, **own}); rows = {x for t in own.values() for x in table.findall(t)}
        for i in set(local) | rows:
            f = whole.get(i) or local.get(i) or M['Facts']()
            if i in rows and i in tab and not f.declared: f.declared, f.described = tab[i][0], True; f.args |= tab[i][1]
            if i in M['FRAMEWORK'] or not (f.declared or i in handled): continue
            f.args |= help_.get(i, set())
            declared = {M['normal'](a) for a in f.args} | {M['normal'](a['id']) for a in descriptor.get(i, {}).get('args', [])}
            unread = sorted('|'.join(g) for g in keys.get(i, ()) if g and not (declared | M['HOST_KEYS']) & {M['normal'](k) for k in g})
            ids[i] = {'described': f.described, 'args': sorted(f.args), 'undeclared': unread, 'kind': f.kind or 'mutation', 'palette': f.palette, 'audience': f.audience, 'at': f.declared or '', 'shown': bool(f.declared) or i in descriptor, 'row': i in rows, 'handled': i in handled or any(f'"{i}"' in t for p, t in own.items() if p != (f.declared or '').rsplit(':', 1)[0])}
        out[label] = {'ids': ids, 'handled': sorted(handled)}
    return out
here = os.getcwd(); roots = [os.path.realpath(a) for a in sys.argv[1:]]; trees = [tree(r) for r in roots]; os.chdir(here); names = [os.path.basename(r) if os.path.basename(r) != 'semio' else 'live' for r in roots]; view = trees[0]; lines = [f'# 📇️ Commands: {names[0]} against {" and ".join(names[1:])}', '']; lost_total = {}
lines += ['| editor | ' + ' | '.join(names) + ' | ' + ' | '.join(f'only in {n}' for n in names[1:]) + ' |', '|' + '---|' * (2 * len(names))]
for e in sorted(set().union(*trees)):
    have = [set(t.get(e, {'ids': {}})['ids']) for t in trees]; lost = [sorted(h - have[0]) for h in have[1:]]
    for n, l in zip(names[1:], lost): lost_total.setdefault(n, {})[e] = l
    lines.append(f'| {e} | ' + ' | '.join(str(len(h)) for h in have) + ' | ' + ' | '.join(', '.join(l) or '-' for l in lost) + ' |')
unrowed = [(n, e, i) for n, t in zip(names[1:], trees[1:]) for e, d in sorted(t.items()) for i, x in sorted(d['ids'].items()) if x['row'] and e in view and any(y['row'] for y in view[e]['ids'].values()) and not view[e]['ids'].get(i, {'row': False})['row']]
lines += ['', f'## Registered in the command table of another tree, not in this one ({len(unrowed)})', ''] + [f'- {n}: {e} `{i}`' for n, e, i in unrowed]
base = trees[-1]; groups = {'new against ' + names[-1]: [], 'already in ' + names[-1]: []}; bare = []; dead = []; hidden = []
for e, d in sorted(view.items()):
    for i, f in sorted(d['ids'].items()):
        new = i not in base.get(e, {'ids': {}})['ids']
        if f['undeclared'] and f['audience'] in (None, 'agent'): groups[('new against ' if new else 'already in ') + names[-1]].append((e, i, f['undeclared'], f['args'], f['at']))
        if new and not f['described']: bare.append((e, i, f['at']))
        if f['row'] and not f['shown']: hidden.append((e, i, f['at']))
        if not f['handled']: dead.append((e, i, f['at']))
for g, r in groups.items(): lines += ['', f'## Arguments read but not declared, {g} ({len(r)})', '', '| editor | command | not declared | declared |', '|---|---|---|---|'] + [f'| {e} | `{i}` | {", ".join(u)} | {", ".join(a) or "-"} |' for e, i, u, a, _ in r]
lines += ['', f'## New commands without a description ({len(bare)})', ''] + [f'- {e} `{i}`' for e, i, _ in bare] + ['', f'## Declared, but named nowhere else in the plugin ({len(dead)})', ''] + [f'- {e} `{i}`' for e, i, _ in dead]
lines += ['', f'## In the command table, declaration not found by the scanner ({len(hidden)})', ''] + [f'- {e} `{i}`' for e, i, _ in hidden]
open(T + '/live-tree/view-commands.md', 'w', encoding='utf8').write('\n'.join(lines) + '\n'); json.dump({'trees': names, 'commands': trees}, open(T + '/live-tree/view-commands.json', 'w', encoding='utf8'), ensure_ascii=False)
for n in names: print(n, sum(len(d['ids']) for d in trees[names.index(n)].values()), 'commands')
for n, es in lost_total.items(): print('only in', n, sum(map(len, es.values())), {e: l for e, l in es.items() if l})
print('row in another tree, not here', unrowed[:20]); print({g: len(r) for g, r in groups.items()}, 'without description', len(bare), 'named nowhere else', len(dead), 'not declared', len(hidden))
