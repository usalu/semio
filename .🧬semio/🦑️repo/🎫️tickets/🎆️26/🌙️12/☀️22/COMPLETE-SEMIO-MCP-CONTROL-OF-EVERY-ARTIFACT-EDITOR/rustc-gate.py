#!/usr/bin/env python3
"""🚧️ A rustc wrapper that keeps a small memory request true: it measures each compile, ends one that passes GATE_LIMIT_MB and remembers that crate as heavy, and refuses known heavy ones at once unless GATE_ALLOW names them.
GATE_LOG gets one line per compile: <crate> <peak MiB> ok|failed|killed|refused <limit>; a crate is heavy for every limit up to the one it passed. Use: NATIVE_WRAPPER=<this file> with `cargo build --keep-going`."""
import os, subprocess, sys, time
rustc, arguments = sys.argv[1], sys.argv[2:]
name = arguments[arguments.index('--crate-name') + 1] if '--crate-name' in arguments else None
if name is None or name == '___' or '--print' in ' '.join(arguments):
    os.execv(rustc, [rustc, *arguments])
log, limit = os.environ['GATE_LOG'], int(os.environ['GATE_LIMIT_MB'])
allow = set(os.environ.get('GATE_ALLOW', '').split())
def note(peak, what):
    with open(log, 'a') as out: out.write(f'{name} {peak} {what} {limit}\n')
heavy = {line.split()[0] for line in open(log) if line.split()[2] == 'killed' and int(line.split()[3]) >= limit} if os.path.exists(log) else set()
if name in heavy and name not in allow:
    note(0, 'refused'); sys.exit(f'rustc-gate: {name} is heavy, built in its own run')
child = subprocess.Popen([rustc, *arguments], start_new_session=True)
killed, polled = False, 0
while True:
    pid, status, usage = os.wait4(child.pid, os.WNOHANG)
    if pid: break
    rows = subprocess.run(['ps', '-o', 'rss=', '-g', str(child.pid)], capture_output=True, text=True).stdout.split()
    polled = max(polled, sum(map(int, rows)) // 1024)
    if polled > limit and not killed:
        killed = True; os.killpg(child.pid, 9)
    time.sleep(0.2)
peak = max(polled, usage.ru_maxrss // (1 << 20 if sys.platform == 'darwin' else 1 << 10))
code = os.waitstatus_to_exitcode(status)
note(peak, 'killed' if killed else 'ok' if code == 0 else 'failed')
if killed: sys.exit(f'rustc-gate: {name} passed {limit} MB')
sys.exit(code if code >= 0 else 1)
