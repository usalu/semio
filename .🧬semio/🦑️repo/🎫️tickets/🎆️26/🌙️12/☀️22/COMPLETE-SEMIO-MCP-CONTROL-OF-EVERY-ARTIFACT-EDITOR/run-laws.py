#!/usr/bin/env python3
"""🧷️ Runs every law of one built test binary in its own process with a time limit: python3 run-laws.py <package dir in the copy> <binary> <out file> [filter] [seconds]"""
import concurrent.futures as c, os, subprocess, sys
R = '/Users/ueli/Documents/semio'; cwd, binary, out = f'{R}/.cache/native-mcp/src/{sys.argv[1]}', os.path.abspath(sys.argv[2]), sys.argv[3]
part = sys.argv[4] if len(sys.argv) > 4 else ''; limit = float(sys.argv[5]) if len(sys.argv) > 5 else 60
env = {**os.environ, 'RUST_MIN_STACK': os.environ.get('RUST_MIN_STACK', '67108864'), 'RUST_BACKTRACE': os.environ.get('RUST_BACKTRACE', '0'), 'SEMIO_LANGUAGE': 'en', 'SEMIO_TEST_ARTIFACT_DIR': f'{R}/.cache/native-mcp/test-artifacts', 'CARGO_MANIFEST_DIR': cwd}
names = [l[:-6] for l in subprocess.run([binary, '--list'], cwd=cwd, env=env, capture_output=True, text=True).stdout.splitlines() if l.endswith(': test') and part in l]
def run(name):
    try: r = subprocess.run([binary, '--exact', name, '--nocapture', '--include-ignored'], cwd=cwd, env=env, capture_output=True, timeout=limit); return name, 'ok' if r.returncode == 0 else f'FAILED {r.returncode}', (r.stdout + r.stderr).decode(errors='replace')
    except subprocess.TimeoutExpired as e: return name, 'TIMEOUT', ((e.stdout or b'') + (e.stderr or b'')).decode(errors='replace')
with c.ThreadPoolExecutor(3) as pool: rows = list(pool.map(run, names))
with open(out, 'w', encoding='utf8') as f:
    for name, state, text in rows: f.write(f'{state} {name}\n' + ('' if state == 'ok' else text[-6000:] + '\n'))
print(sum(s == 'ok' for _, s, _ in rows), 'ok of', len(rows))
for name, state, text in rows:
    if state != 'ok':
        lines = text.split('\n'); i = next((k for k, l in enumerate(lines) if 'panicked at' in l), None)
        print(state, name, '\n    ', ' | '.join(lines[i:i + 4])[-520:] if i is not None else '')
