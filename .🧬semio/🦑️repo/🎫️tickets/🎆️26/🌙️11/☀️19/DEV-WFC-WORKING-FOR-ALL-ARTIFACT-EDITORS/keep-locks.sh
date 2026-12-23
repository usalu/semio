#!/bin/zsh
# 🔒️ Keeps the lock files of the wfc workspaces, the hub and the root current while cargo runs wait in the capacity queue.
# A framework manifest that arrives from another machine makes them stale, and `repo cargo` passes --locked.
# Only workspace members are updated, offline: third-party versions stay as they are.
# The loop watches the five editors only: the hub alone takes 1 GB per check, so `once` adds it, the bridge and the root before a shared build.
# Usage: keep-locks.sh [once]
cd /Users/ueli/Documents/semio 2>/dev/null || cd "$(dirname "$0")/../../../../../../../.."
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never LC_ALL=en_US.UTF-8
stamp=$(mktemp -t keep-locks); touch -t 200001010000 $stamp; next=$(mktemp -t keep-locks)
MANIFESTS="$(ls -d ✏️s/🔌️plugins/🀄️wfc/🗿️artifacts/*/Cargo.toml)"
[ "$1" = once ] && MANIFESTS="$MANIFESTS $(ls -d ✏️s/🔌️plugins/🀄️wfc/🏭️bridge/Cargo.toml) $(ls -d ✏️s/🔌️plugins/🀄️wfc/Cargo.toml) 🌎️hub/Cargo.toml Cargo.toml"
cargo(){ repo cargo --store=shared --configuration=prototype -- "$@"; }
while :; do
  touch $next
  if [ -n "$(find 🧰️framework ✏️s 🌎️hub Cargo.toml \( -name .cache -o -name node_modules -o -name target \) -prune -o -name Cargo.toml -newer $stamp -print -quit 2>/dev/null)" ]; then
    failed=0
    for m in ${=MANIFESTS}; do
      cargo metadata --offline --locked --format-version 1 --manifest-path $m >/dev/null 2>&1 && continue
      cargo update --workspace --offline --manifest-path $m >/dev/null 2>$next.err
      if cargo metadata --offline --locked --format-version 1 --manifest-path $m >/dev/null 2>$next.err; then echo "$(date +%T) repaired ${m%/Cargo.toml}"
      else failed=1; echo "$(date +%T) FAILED ${m%/Cargo.toml}: $(grep -aE '^error|Caused|failed|no matching' $next.err | head -3 | tr '\n' ' ' | cut -c1-300)"; fi
    done
    [ $failed = 0 ] && touch -r $next $stamp
  fi
  [ "$1" = once ] && exit ${failed:-0}
  sleep 60
done
