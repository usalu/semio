#!/bin/sh
# Refresh the artifact, bridge and EPW locks offline, then check --lib every energy artifact workspace member and the EPW extension by package name with EDITOR_JOBS (2) jobs; EDITOR_LOCKED=1 skips the locks. Run from the repository root.
set -u
J=${EDITOR_JOBS:-2}
export SEMIO_LANGUAGE=en
P='✏️s/🔌️plugins/🔋️energy'
M="$P/🗿️artifacts/🔋️model/Cargo.toml"
E="$P/🧩️extensions/🌦️epw/Cargo.toml"
L=.cache/energy-goal
[ -e $L/no-cargo ] && { echo paused; exit 3; }
[ "${EDITOR_LOCKED:-}" = 1 ] || {
: > $L/editor-lock.log
for W in "$M" "$P/🏭️bridge/Cargo.toml" "$E"; do
  repo cargo --store=shared --configuration=prototype -- update --manifest-path "$W" --workspace --offline >> $L/editor-lock.log 2>&1 || { echo "lock failed: $W"; exit 1; }
done
}
echo locked
set --
while IFS= read -r c; do set -- "$@" -p "$c"; done < "$(dirname "$0")/editor-check-order.txt"
repo cargo --store=shared --configuration=prototype --parallelism="$J" -- check --manifest-path "$M" "$@" --lib --keep-going --jobs "$J" > $L/editor-batch-check.log 2>&1
echo artifact exit $?
[ -e $L/no-cargo ] && { echo paused; exit 3; }
repo cargo --store=shared --configuration=prototype --parallelism="$J" -- check --manifest-path "$E" -p semio-s-plugin-energy-epw --lib --keep-going --jobs "$J" > $L/editor-epw-check.log 2>&1
echo epw exit $?
