"""👀️ Calls host-identity-check.ts after each change of the two files that name the graph service; ends when they disagree or do not load twice in a row. Usage: python3 -I host-identity-watch.py [--minutes 900]"""
import hashlib, os, subprocess, sys, time
HERE = os.path.dirname(os.path.abspath(__file__))
ROOT = '/Users/ueli/Documents/semio'
BUN = '/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun'
BUILD = ROOT + '/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/'
FILES = [BUILD + '🏡️resident/📨️protocol/📍️endpoint/🏠️host/🟨️.mjs', BUILD + '🧭️invocation/🛰️plan/🟦️.ts']


def shas():
    return [hashlib.sha256(open(f, 'rb').read()).hexdigest()[:8] if os.path.exists(f) else 'gone' for f in FILES]


def check():
    done = subprocess.run([BUN, HERE + '/host-identity-check.ts', BUILD], cwd=ROOT, capture_output=True, text=True, timeout=60, env={**os.environ, 'BUN_RUNTIME_TRANSPILER_CACHE_PATH': '0', 'SEMIO_REPO_SELF_REINSTALL': 'off'})
    return done.returncode, (done.stdout.strip() or done.stderr.strip())[-400:]


minutes = int(sys.argv[sys.argv.index('--minutes') + 1]) if '--minutes' in sys.argv else 900
end, seen = time.time() + minutes * 60, None
while time.time() < end:
    now = shas()
    if now != seen:
        code, text = check()
        if code:
            time.sleep(25)
            code, text = check()
        print(time.strftime('%T'), 'host', now[0], 'plan', now[1], '|', text, flush=True)
        if code:
            sys.exit(1)
        seen = now
    time.sleep(15)
