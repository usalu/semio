#!/bin/zsh
# 🧊️ Starts one wfc React playground from a frozen serving copy in ~/.cache/semio-wfc and checks that the live checkout's build store stayed as it was.
# Usage: serve-frozen.sh <bitmap|grid2d|wfc2d|grid3d|wfc3d> <log> [serve2|serve]
# serve2 first takes the later corrections of tree2 (serve-sync.sh); SERVE_FROZEN_SYNC=off keeps it as it is.
# SERVE_FROZEN_NETWORK=off points every download at a closed local port: nothing is fetched, the start fails at the first missing item and
# leaves the stores born so far, which the next start fills from the staged caches (serve-frozen-seed.sh).
# Start the variants one at a time.
export LC_ALL=en_US.UTF-8
here=${0:A:h}; live=/Users/ueli/Documents/semio; 
die() { print -r -- "refused: $1" >&2; exit 1 }
[ $# = 2 ] || [ $# = 3 ] || die "usage: serve-frozen.sh <variant> <log> [serve2|serve]"
variant=$1; log=${2:A}; name=${3:-serve2}
case $name in serve|serve2) copy=$HOME/.cache/semio-wfc/$name ;; *) die "unknown copy $name" ;; esac
case $variant in bitmap|grid2d|wfc2d|grid3d|wfc3d) ;; *) die "unknown variant $variant" ;; esac
[ -f "$copy/📋️project.json" ] && [ -f "$copy/package.json" ] && [ -d "$copy/.git" ] && [ ! -L "$copy/.git" ] || die "no complete copy at $copy"
[ "${copy:A}" = "$copy" ] || die "$copy is reached through a link"
sync=${SERVE_FROZEN_SYNC:-on}
network=${SERVE_FROZEN_NETWORK:-on}

for variable in ${(k)parameters[(I)(SEMIO|NX|CARGO)_*]}; do unset $variable; done
unset REPO_ROOT
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
if [ "$network" = off ]; then
  export http_proxy=http://127.0.0.1:9 https_proxy=http://127.0.0.1:9 HTTP_PROXY=http://127.0.0.1:9 HTTPS_PROXY=http://127.0.0.1:9 ALL_PROXY=http://127.0.0.1:9
  export no_proxy=localhost,127.0.0.1 NO_PROXY=localhost,127.0.0.1
fi

busy=$(pgrep -fl '(^|/)cargo (build|check|test|run|clippy|rustc|metadata|fetch|update) |(^|/)rustc |repo (rustc|cargo|run|run-many|affected|test|exec|cache)( |$)')
[ -z "$busy" ] || die "a cargo run is active:\n$(print -r -- "$busy" | cut -c1-160 | head -5)"
pgrep -f "playground $variant react" >/dev/null && die "a $variant playground is already running"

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

short=$HOME/.l/$(printf %s "$copy" | shasum -a 256 | cut -c1-4)
need=38; [ -d "$short/x" ] && need=28
free=$(( $(df -k /System/Volumes/Data | awk 'NR==2{print $4}') / 1048576 ))
[ $free -ge $need ] || die "$free GiB free, $need GiB needed (host floor 22.8 GiB; a first start writes about 15 GiB: compiler image 6.3, host-tool lanes 3.8, products 2.5, tools 1.2, other 0.5)"

if [ "$sync" != off ] && [ $name = serve2 ]; then
  "$here/serve-sync.sh" $name || die "sync from tree2 failed"
  leaks=$(links) || die "links of the copy lead into the live checkout:\n$leaks"
fi

fingerprint() { stat -f '%i %N' "$live/.cache/b/r" "$live/.cache/b/r/m"; ls "$live/.cache/b" }
"$here/serve-frozen-seed.sh" $name || die "seeding the caches failed"
before=$(fingerprint)
print -r -- "live store before:\n$before"
mkdir -p "${log:h}"
python3 -I - "$copy" "$log" "$variant" <<'PY'
import subprocess, sys
copy, log, variant = sys.argv[1:]
subprocess.Popen(["repo", "dev", "playground", variant, "react", "prototype"], cwd=copy, stdin=subprocess.DEVNULL, stdout=open(log, "wb"), stderr=subprocess.STDOUT, start_new_session=True)
PY
sleep 15
(cd "$copy" && "$here/wait-playground.sh" "$log" "$variant")
after=$(fingerprint)
print -r -- "live store after:\n$after"
status_=0
[ "$before" = "$after" ] || { print "WARNING: the live build store changed (compare inodes and names above)"; status_=1 }
[ -d "$short" ] && print "compiler images of the copy: $short" || print "NOTE: $short does not exist (yet)"
named=$(grep -aF "$live/" "$log" | grep -avF "${here}/" | head -3 | cut -c1-300)
[ -z "$named" ] || { print -r -- "WARNING: the log names the live checkout:\n$named"; status_=1 }
leaks=$(links) || { print -r -- "WARNING: links into the live checkout appeared:\n$leaks"; status_=1 }
exit $status_
