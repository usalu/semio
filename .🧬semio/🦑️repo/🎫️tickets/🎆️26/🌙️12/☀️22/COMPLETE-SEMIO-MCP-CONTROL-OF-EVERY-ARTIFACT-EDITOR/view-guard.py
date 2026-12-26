#!/usr/bin/env python3
"""🛂️ The one tree the final build chain takes: the frozen view, at the digest freeze.md names. view-guard.py verify | check [<tree>].
verify reads every source file once (view-digest.py, some minutes) and writes a token; check (seconds) refuses another tree, an unfrozen view, a changed freeze or a file written since the token."""
import json, os, pathlib, re, subprocess, sys
ticket = pathlib.Path(__file__).resolve().parent
view = (ticket.parents[6] / '.cache/live-tree/view').resolve()
token = ticket.parents[6] / '.cache/native-mcp/final-build/view.verified'
def refuse(why): sys.exit(f'view-guard: {why}')
freeze = (ticket / 'freeze.md').read_text(encoding='utf8')
if 'view: frozen' not in freeze.split('\n', 1)[0]: refuse('freeze.md does not say the view is frozen')
named = re.search(r'view-digest\.py`[^|]*\|\s*`([0-9a-f]{64})`', freeze)
if not named: refuse('freeze.md names no view-digest of the view')
mode = sys.argv[1] if len(sys.argv) > 1 else ''
if len(sys.argv) > 2 and pathlib.Path(sys.argv[2]).resolve() != view: refuse(f'{sys.argv[2]} is not the frozen view {view}')
if mode == 'verify':
    ran = subprocess.run([sys.executable, str(ticket / 'view-digest.py'), 'compare', str(view)], capture_output=True, text=True)
    found = re.search(r'digest of the whole ([0-9a-f]{16})', ran.stdout)
    if not found or not named[1].startswith(found[1]): refuse(f'the view reads {found[1] if found else "?"}, freeze.md names {named[1][:16]}:\n{ran.stdout[-800:]}')
    token.parent.mkdir(parents=True, exist_ok=True)
    token.write_text(named[1])
    print(f'view-guard: verified {named[1][:16]}')
elif mode == 'check':
    if not token.exists() or token.read_text() != named[1]: refuse(f'no verification of {named[1][:16]}: run view-guard.py verify')
    newer = subprocess.run(['find', str(view), '(', '-name', 'target', '-o', '-name', 'node_modules', '-o', '-name', '.cache', ')', '-prune', '-o', '-type', 'f', '-newer', str(token), '-print'], capture_output=True, text=True).stdout.split('\n')
    if any(newer): refuse(f'written since the verification: {[path for path in newer if path][:5]}')
else: refuse('usage: view-guard.py verify | check [<tree>]')
