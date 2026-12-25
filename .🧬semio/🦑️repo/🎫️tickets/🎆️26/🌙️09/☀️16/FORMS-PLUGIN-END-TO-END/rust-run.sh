#!/bin/sh
# 🔎️ Checks or tests the Forms Cargo workspaces and keeps the log in 🗑️generated/rust/<log-name>.log. For the coordinator's loop; agents call rust-check.sh.
# rust-run.sh fleet <log-name> [worker|any]      cargo check --lib --tests of the artifact workspace on a fleet worker
# rust-run.sh local <log-name> [crate...]        cargo check --tests --keep-going here (default: the whole artifact workspace, then the procedural question provider; semio-hub-forms* crates use the hub workspace)
# rust-run.sh lib <log-name> [crate...]         like local, without the tests: only the shipped code
# rust-run.sh test <log-name> [crate...]         cargo test --no-fail-fast here, same scope
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
mode=$1; name=$2
case "$mode" in fleet|local|lib|test) [ -n "$name" ] ;; *) false ;; esac || { sed -n '3,6s/^# //p' "$here/rust-run.sh" >&2; exit 2; }
shift 2
workspace='✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms'
provider='✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural'
log="$here/🗑️generated/rust/$name.log"; mkdir -p "$here/🗑️generated/rust"; export SEMIO_REMOTE_CACHE_UPLOAD=false
echo "START $(date '+%H:%M:%S') $mode $*" > "$log"
if [ "$mode" = local ]; then verb='check --tests --keep-going'; elif [ "$mode" = lib ]; then verb='check --keep-going'; else verb='test --no-fail-fast'; fi
attempt() { repo cargo --store=shared --configuration=prototype --parallelism=1 --offload=never --language=en -- $verb --manifest-path "$@" > "$log.part" 2>&1; result=$?; cat "$log.part" >> "$log"; return $result; }
run() {
  manifest=$1; shift; echo "WORKSPACE $manifest" >> "$log"; attempt "$manifest" "$@"; result=$?
  if [ $result -ne 0 ] && grep -q 'cannot update the lock file' "$log.part"; then
    echo "LOCK refresh $manifest" >> "$log"
    repo cargo --store=shared --configuration=prototype --language=en -- update --workspace --offline --manifest-path "$manifest" >> "$log" 2>&1 && { attempt "$manifest" "$@"; result=$?; }
  fi
  rm -f "$log.part"; return $result
}
if [ "$mode" = fleet ]; then
  repo fleet run --on="${1:-any}" --memory="${FLEET_MEMORY:-3072}" --headroom="${FLEET_MEMORY:-3072}" --seconds=3600 cargo check --lib --tests --configuration=prototype "$workspace" --language=en >> "$log" 2>&1; code=$?
elif [ $# -eq 0 ]; then
  run "$workspace/Cargo.toml" --workspace; code=$?
  [ -n "$FORMS_ONLY" ] || { run "$provider/Cargo.toml" --workspace; second=$?; [ $code -ne 0 ] || code=$second; }
else
  packages=""; for crate in "$@"; do packages="$packages -p $crate"; done
  manifest="$workspace/Cargo.toml"; case "$1" in semio-hub-*) manifest='🌎️hub/Cargo.toml' ;; esac
  run "$manifest" $packages; code=$?
fi
echo "EXIT $code $(date '+%H:%M:%S')" >> "$log"
grep -E '^WORKSPACE|^LOCK|^error|could not compile|test result:|^test .*FAILED|^EXIT|refused|tempfail' "$log" | cut -c1-300 | head -120
exit $code
