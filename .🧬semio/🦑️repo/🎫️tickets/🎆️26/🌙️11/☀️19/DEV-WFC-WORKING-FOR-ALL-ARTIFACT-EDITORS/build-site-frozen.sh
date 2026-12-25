#!/bin/zsh
# 🌐️ Builds the wfc static site from the frozen serving copy ~/.cache/semio-wfc/serve2 into a Pages folder, and checks that the live checkout's build store stayed as it was.
# Usage: build-site-frozen.sh <destination> <log> [prototype|release] [--check|--preview]
# --check runs every refusal check and prints the command without running it; --preview builds, and lists what would be written without writing it.
# SERVE_FROZEN_BUSY=allow builds beside another cargo run; SERVE_FROZEN_NEED_GIB replaces the free space the start requires.
# SERVE_FROZEN_SYNC=off and SERVE_FROZEN_NETWORK=off as for serve-frozen.sh; SEMIO_WASM_OPT is passed on (0 skips wasm-opt). It never commits or pushes.
export LC_ALL=en_US.UTF-8
here=${0:A:h}; live=/Users/ueli/Documents/semio; copy=$HOME/.cache/semio-wfc/serve2
die() { print -r -- "refused: $1" >&2; exit 1 }
usage="usage: build-site-frozen.sh <destination> <log> [prototype|release] [--check|--preview]"
[ $# -ge 2 ] || die "$usage"
destination=${1:A}; log=${2:A}; shift 2
mode=release; check=off; preview=()
for option in "$@"; do
  case $option in prototype|release) mode=$option ;; --check) check=on ;; --preview) preview=(--dry-run) ;; *) die "$usage" ;; esac
done
[ -f "$copy/📋️project.json" ] && [ -f "$copy/package.json" ] && [ -d "$copy/.git" ] && [ ! -L "$copy/.git" ] || die "no complete copy at $copy"
[ "${copy:A}" = "$copy" ] || die "$copy is reached through a link"
[ -d "$destination" ] && [ -f "$destination/CNAME" ] || die "$destination is no Pages folder (no CNAME)"
case $destination/ in $live/*|$copy/*) die "the destination lies inside a checkout" ;; esac
sync=${SERVE_FROZEN_SYNC:-on}
network=${SERVE_FROZEN_NETWORK:-on}
wasmopt=${SEMIO_WASM_OPT:-}
shared=${SERVE_FROZEN_BUSY:-refuse}

for variable in ${(k)parameters[(I)(SEMIO|NX|CARGO|VITE|S)_*]}; do unset $variable; done
unset REPO_ROOT
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off SEMIO_UNIT_CACHE_REMOTE=off
export UV_OFFLINE=1
export RUSTUP_INIT_SKIP_PATH_CHECK=yes
[ -z "$wasmopt" ] || export SEMIO_WASM_OPT=$wasmopt
if [ "$network" = off ]; then
  export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9
  export no_proxy=localhost,127.0.0.1,::1,[::1],0.0.0.0 NO_PROXY=localhost,127.0.0.1,::1,[::1],0.0.0.0
fi

links() {
  python3 -I - "$copy" "$live" <<'PY'
import os, sys
copy, live = sys.argv[1], os.path.realpath(sys.argv[2])
bad = []
for root, folders, files in os.walk(copy):
    for name in folders + files:
        path = os.path.join(root, name)
        if os.path.islink(path):
            target = os.path.realpath(path)
            if target == live or target.startswith(live + "/"):
                bad.append(f"{path} -> {target}")
print("\n".join(bad[:10]))
sys.exit(bool(bad))
PY
}
leaks=$(links) || die "links of the copy lead into the live checkout:\n$leaks"

command=(repo run semio-hub-wfc-component:build-site -c $mode -- --destination "$destination" $preview)
busy=$(pgrep -fl '(^|/)cargo (build|check|test|run|clippy|rustc|metadata|fetch|update) |(^|/)rustc |repo (rustc|cargo|run|run-many|affected|test|exec|cache)( |$)')
short=$HOME/.l/$(printf %s "$copy" | shasum -a 256 | cut -c1-4)
need=38; [ -d "$short/x" ] && need=28
need=${SERVE_FROZEN_NEED_GIB:-$need}
free=$(( $(df -k /System/Volumes/Data | awk 'NR==2{print $4}') / 1048576 ))

if [ $check = on ]; then
  [ -z "$busy" ] || print -r -- "would refuse now, a cargo run is active:\n$(print -r -- "$busy" | cut -c1-160 | head -5)"
  [ $free -ge $need ] || print -r -- "would refuse now: $free GiB free, $need GiB needed"
  [ "$sync" = off ] || "$here/serve-sync.sh" serve2 --dry-run
  print -r -- "would run in $copy: ${(q-)command}"
  exit 0
fi
[ -z "$busy" ] || [ $shared = allow ] || die "a cargo run is active:\n$(print -r -- "$busy" | cut -c1-160 | head -5)"
[ $free -ge $need ] || die "$free GiB free, $need GiB needed"

if [ "$sync" != off ]; then
  "$here/serve-sync.sh" serve2 || die "sync from tree2 failed"
  leaks=$(links) || die "links of the copy lead into the live checkout:\n$leaks"
fi

fingerprint() { stat -f '%i %N' "$live/.cache/b/r" "$live/.cache/b/r/m"; ls "$live/.cache/b" }
"$here/serve-frozen-seed.sh" serve2 || die "seeding the caches failed"
before=$(fingerprint)
print -r -- "live store before:\n$before"
mkdir -p "${log:h}"
(cd "$copy" && "${command[@]}" < /dev/null 2>&1) | tee "$log"
status_=$pipestatus[1]
after=$(fingerprint)
print -r -- "live store after:\n$after"
[ "$before" = "$after" ] || { print "WARNING: the live build store changed (compare inodes and names above)"; status_=1 }
named=$(grep -aF "$live/" "$log" | grep -avF "${here}/" | head -3 | cut -c1-300)
[ -z "$named" ] || { print -r -- "WARNING: the log names the live checkout:\n$named"; status_=1 }
leaks=$(links) || { print -r -- "WARNING: links into the live checkout appeared:\n$leaks"; status_=1 }
exit $status_
