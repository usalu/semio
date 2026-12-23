#!/bin/zsh
# 🌱️ Clones the package-manager caches staged in ~/.cache/semio-wfc/serve-seed into the stores of the serving copy, as far as `repo` has born them.
# Usage: serve-frozen-seed.sh        Idempotent. Caches only: no install record, receipt or partition descriptor is written.
# A store that is not born yet is left alone, because a hand-made partition would be set aside by `repo`.
export LC_ALL=en_US.UTF-8
python3 -I - "$HOME/.cache/semio-wfc/serve" "$HOME/.cache/semio-wfc/serve-seed" <<'PY'
import ctypes, os, sys
copy, seed = sys.argv[1:]
libc = ctypes.CDLL(None, use_errno=True)
stores = [("bun-cache", "d", "bun-cache"), ("uv-cache", "d", "python/uv-cache"), ("downloads", "t", "downloads"), ("cargo-home/registry", "r", "cargo/home/registry")]

def clone(source, target, count):
    if not os.path.lexists(target):
        if libc.clonefile(os.fsencode(source), os.fsencode(target), 1) != 0:
            raise OSError(ctypes.get_errno(), os.strerror(ctypes.get_errno()), target)
        count[0] += 1
    elif os.path.isdir(source) and not os.path.islink(source) and os.path.isdir(target) and not os.path.islink(target):
        for name in os.listdir(source):
            clone(os.path.join(source, name), os.path.join(target, name), count)

for name, partition, inside in stores:
    base = os.path.join(copy, ".cache/b", partition)
    born = os.path.isdir(os.path.join(base, "m")) and os.path.exists(os.path.join(base, "image.json")) and any(os.path.exists(os.path.join(base, mark)) for mark in ("fixed.dir", "fixed.dmg"))
    source, target = os.path.join(seed, name), os.path.join(base, "m", inside)
    if not born or not os.path.isdir(source):
        print(f"seed {name}: waiting (store {partition} not born)" if not born else f"seed {name}: nothing staged")
        continue
    if os.path.realpath(base) != base:
        sys.exit(f"seed refused: {base} is reached through a link")
    count = [0]
    try:
        os.makedirs(os.path.dirname(target), exist_ok=True)
        clone(source, target, count)
        print(f"seed {name}: {count[0]} entries cloned into {target}")
    except OSError as error:
        print(f"seed {name}: not cloned ({error.strerror}); a mounted image is another volume")
PY
