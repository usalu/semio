#!/bin/sh
# [TURN=<name> PATCHES="<name> …"] before-apply.sh [<repository> [<folder of the installed binary>]]: copies what the way back needs, before the sync chain is applied. Changes nothing that exists; stops when sync is not off, when a copy exists already, or when a file changes while it is copied.
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_DOWNLOADS=off
set -eu
L=${1:-/Users/ueli/Documents/semio}; N=${2:-"$HOME/Library/Application Support/semio/fleet/entry/native"}
F=$L/.cache/f; T=$F/before-${TURN:-chain-2026-12-23}; PATCHES=${PATCHES:-10-turn-2 20-replica 30-slice-2}; O=$(cd "$(dirname "$0")" && pwd)
fail(){ echo "stopped: $1" >&2; exit 1; }
sum(){ shasum -a 256 "$1" | cut -d' ' -f1; }
grep -Eq '"enabled": *false' "$F/sync.json" || fail "sync.json does not say off"
[ ! -e "$T" ] || fail "$T exists already"
for p in $PATCHES; do [ -f "$O/$p.patch" ] || fail "$p.patch is missing"; done
mkdir "$T" "$T/state" "$T/native" "$T/boot"
keep(){ a=$(sum "$1"); cp -c -p "$1" "$2/" 2>/dev/null || cp -p "$1" "$2/"; b=$(sum "$2/$(basename "$1")"); c=$(sum "$1"); [ "$a" = "$b" ] && [ "$a" = "$c" ] || fail "$1 changed while it was copied"; echo "$a  ${2#"$T"/}/$(basename "$1")" >> "$T/SHA256SUMS"; }
for n in state.ckp state.ckp.prev state.wal state.wal.prev sync.json; do if [ -f "$F/$n" ]; then keep "$F/$n" "$T/state"; else echo "absent $n" | tee -a "$T/ABSENT"; fi; done
for n in repo repo.digest build.json gate.json; do if [ -f "$N/$n" ]; then keep "$N/$n" "$T/native"; else echo "absent native/$n" | tee -a "$T/ABSENT"; fi; done
for n in boot.mjs boot.sh boot.ps1 boot.prev.mjs entry.json worktree; do if [ -f "$N/../$n" ]; then keep "$N/../$n" "$T/boot"; else echo "absent boot/$n" | tee -a "$T/ABSENT"; fi; done
[ -f "$T/native/repo" ] || fail "no installed binary in $N"
python3 -I - "$L" "$T" "$O" "$PATCHES" <<'P'
import hashlib, os, re, sys, tarfile
root, target, chain, patches = sys.argv[1:]
names = set()
for patch in patches.split():
    names |= {m for m in re.findall(r'^(?:---|\+\+\+) "?[ab]/(.*?)"?(?:\t.*)?$', open(f'{chain}/{patch}.patch', encoding='utf8').read(), re.M)}
there = sorted(name for name in names if os.path.isfile(f'{root}/{name}'))
with tarfile.open(f'{target}/sources.tar', 'w') as tar:
    for name in there: tar.add(f'{root}/{name}', arcname=name, recursive=False)
with tarfile.open(f'{target}/sources.tar') as tar:
    for name in there:
        assert tar.extractfile(name).read() == open(f'{root}/{name}', 'rb').read(), f'{name} changed while it was copied'
open(f'{target}/NEW-FILES', 'w', encoding='utf8').write(''.join(f'{name}\n' for name in sorted(names - set(there))))
print(f'sources: {len(there)} files kept, {len(names) - len(there)} are new')
P
(cd "$T" && shasum -a 256 sources.tar >> SHA256SUMS && shasum -a 256 -c SHA256SUMS >/dev/null) || fail "the check sums do not match"
echo "kept in $T"; cat "$T/SHA256SUMS"
