"""🛟️ Snapshots every uncommitted file outside the shared tree and reports files that fell back to HEAD.

Usage: python3 live-edit-backup.py [rounds] [pause seconds]; snapshots share unchanged files through hard links.
"""
import hashlib, os, shutil, subprocess, sys, time

ROOT = '/Users/ueli/Documents/semio'
BASE = os.path.expanduser('~/semio-rescue/live-20261222')
GIT = ['git', '--no-optional-locks', '-c', 'core.quotepath=off']


def dirty():
    out = subprocess.run(GIT + ['status', '--porcelain=v1', '-z', '--no-renames', '--untracked-files=all'], cwd=ROOT, capture_output=True, check=True).stdout
    return {e[3:] for e in out.split(b'\0') if len(e) > 3}


def digest(path):
    with open(path, 'rb') as f:
        return hashlib.sha256(f.read()).digest()


def snapshot(previous):
    name = os.path.join(BASE, time.strftime('%d-%H%M%S'))
    root, prior = os.fsencode(name), os.fsencode(previous) if previous else None
    live, count = dirty(), 0
    for p in live:
        src, dst = os.path.join(os.fsencode(ROOT), p), os.path.join(root, p)
        try:
            if os.path.islink(src) or not os.path.isfile(src) or os.path.getsize(src) > 50_000_000:
                continue
            os.makedirs(os.path.dirname(dst), exist_ok=True)
            old = os.path.join(prior, p) if prior else None
            s = os.stat(src)
            if old and os.path.isfile(old) and os.stat(old).st_size == s.st_size and os.stat(old).st_mtime_ns == s.st_mtime_ns:
                os.link(old, dst)
            else:
                shutil.copy2(src, dst)
            count += 1
        except FileNotFoundError:
            continue
    lost = []
    if prior:
        for d, _, files in os.walk(prior):
            for f in files:
                p = os.path.relpath(os.path.join(d, f), prior)
                if p in live:
                    continue
                now = os.path.join(os.fsencode(ROOT), p)
                state = 'MISSING' if not os.path.exists(now) else 'BACK-TO-HEAD' if digest(now) != digest(os.path.join(prior, p)) else None
                if state:
                    lost.append(f'{state} {p.decode()} (copy: {previous})')
    with open(os.path.join(BASE, 'log.txt'), 'a') as log:
        log.write(f'{time.strftime("%F %T")} {name} files={count} fell-back={len(lost)}\n' + ''.join(f'  {l}\n' for l in lost))
    return name


runs = sorted(d.path for d in os.scandir(BASE) if d.is_dir())
previous = runs[-1] if runs else None
for i in range(int(sys.argv[1]) if len(sys.argv) > 1 else 1):
    if i:
        time.sleep(int(sys.argv[2]) if len(sys.argv) > 2 else 600)
    previous = snapshot(previous)
