#!/usr/bin/env python3
"""🧷️ Asks cargo offline what the local entries of one workspace's Cargo.lock should be, leaving out the external versions this machine's index does not know, and puts the lock back: python3 lock-local-edges.py <tree> <workspace> <result file>."""
import os, re, shutil, subprocess, sys
tree, ws, out = sys.argv[1:4]; d = f'{tree}/{ws}'; lock = d + '/Cargo.lock'; kept = open(lock, encoding='utf8').read(); B = os.path.expanduser('~/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin')
env = dict(os.environ, PATH=B + ':' + os.environ['PATH'], CARGO_HOME='/Users/ueli/Documents/semio/.cache/native-mcp/home', RUSTC=B + '/rustc', RUSTC_WRAPPER='', CARGO_BUILD_RUSTC_WRAPPER='', CARGO_BUILD_RUSTC=B + '/rustc'); text, dropped = kept, []
try:
    for _ in range(150):
        open(lock, 'w', encoding='utf8').write(text); r = subprocess.run(['cargo', 'update', '--workspace', '--offline'], cwd=d, env=env, capture_output=True, text=True)
        if r.returncode == 0: shutil.copyfile(lock, out); print('resolved, left out:', dropped); break
        m = re.search(r'requirement `([\w-]+) = "[^"]*"` \(locked to ([^)]+)\)', r.stderr)
        if not m: print('stopped, left out:', dropped, '\n', r.stderr[:900]); break
        head, *blocks = text.split('[[package]]\n'); rest = [b for b in blocks if not b.startswith(f'name = "{m[1]}"\nversion = "{m[2]}"\n')]
        if len(rest) == len(blocks): print('not found', m[0]); break
        dropped.append(f'{m[1]} {m[2]}'); text = head + ''.join('[[package]]\n' + b for b in rest)
finally: open(lock, 'w', encoding='utf8').write(kept)
