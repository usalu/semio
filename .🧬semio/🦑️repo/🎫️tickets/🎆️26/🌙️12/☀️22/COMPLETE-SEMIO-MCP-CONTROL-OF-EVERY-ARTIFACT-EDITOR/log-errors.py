#!/usr/bin/env python3
"""📕️ The distinct compile errors of one or more Cargo logs, grouped by crate, each with place, source line and first hints: python3 log-errors.py [--crate=part] <cargo.log>…"""
import collections, re, sys
only = next((a[8:] for a in sys.argv if a.startswith('--crate=')), ''); seen = collections.OrderedDict()
for f in (a for a in sys.argv[1:] if not a.startswith('--')):
    t = re.sub(r'\x1b\[[0-9;]*m', '', open(f, encoding='utf8', errors='replace').read()); pending = []
    for m in re.finditer(r'(?m)^(error(?:\[E\d+\])?: .*(?:\n(?!error|warning|\{"reason"|    Checking|   Compiling).*)*)', t):
        L = m.group(1).split('\n'); c = re.match(r'error: could not compile `([^`]+)`', L[0])
        if c: seen.setdefault(c[1], collections.OrderedDict()).update((k, v) for k, v in pending); pending = []; continue
        where = next((x.split('-->')[1].strip() for x in L if '-->' in x), ''); where = re.sub(r'^.*/f/w/\d+/t/', '', where); line = next((x.split('|', 1)[1].strip() for x in L if re.match(r'\s*\d+ \|', x)), ''); hint = ' // '.join(x.strip(' =|')[:170] for x in L if re.search(r'\bnote: (?!required)|\bhelp:|expected .*found|not covered|\^ ', x))[:420]
        pending.append(((L[0], where), (line, hint)))
for crate, rows in seen.items():
    if only in crate:
        print(f'### {crate} ({len(rows)})')
        for (head, where), (line, hint) in rows.items(): print('*', head[:230], '@', where[-150:], '\n    ', line[:260], '\n    ', hint)
