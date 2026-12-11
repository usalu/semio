#!/bin/sh
# usage: RELEASE_SNAPSHOT=<root> release-under-hold.sh ; builds the release cohort one component per run while 🗑️generated/HOLD-HEAVY keeps other agents' heavy jobs out, then runs the verdict chain and removes the hold
ticket=$(cd "$(dirname "$0")" && pwd)
g="$ticket/🗑️generated"
v="$g/release-verdicts.txt"
root=$(cd "$ticket/../../../../../../.." && pwd)
mkdir -p "$g" || exit 1
hold="$g/HOLD-HEAVY"
if [ ! -e "$hold" ]; then
  touch "$hold" || exit 1
  trap 'rm -f "$hold"' EXIT
fi
cancel() {
  if [ -n "${suite_pid:-}" ]; then
    kill -TERM "$suite_pid" 2>/dev/null
    wait "$suite_pid"
  fi
  exit "$1"
}
trap 'cancel 130' INT
trap 'cancel 143' TERM
cd "$root" || exit 1
snapshot=${RELEASE_SNAPSHOT:-}
order=${RELEASE_COMPONENT_ORDER:-norm-eurocode-materials norm-eurocode-structural norm-eurocode norm-energy norm}
build_cohort() {
  profile=$1
  for component in $order; do
    attempt=0
    until [ $attempt -ge 3 ]; do
      attempt=$((attempt+1))
      RELEASE_COMPONENT_PROFILE="$profile" RELEASE_SNAPSHOT="$snapshot" RELEASE_SNAPSHOT_OWNER=$$ RELEASE_COMPONENTS="$component" "$ticket/build-release-cohort-live.sh"
      rc=$?
      if [ -s "$g/release-snapshot.path" ]; then
        snapshot=$(cat "$g/release-snapshot.path") || return 1
      fi
      [ "$rc" -eq 0 ] && break
      [ "$attempt" -ge 3 ] || sleep 60
    done
    echo "$profile-component $component attempts=$attempt result=exit=$rc" >> "$v"
    [ "$rc" -eq 0 ] || return "$rc"
  done
  echo "$profile-live-build exit=0 at $(date +%T) (all components)" >> "$v"
}
build_cohort release || exit $?
"$ticket/run-release-suite.sh" &
suite_pid=$!
wait "$suite_pid"
suite=$?
suite_pid=
build_prototype() {
  if [ "${RELEASE_GROUPED_PROTOTYPE:-0}" = 1 ]; then
    RELEASE_COMPONENT_PROFILE=prototype RELEASE_SNAPSHOT="$snapshot" RELEASE_SNAPSHOT_OWNER=$$ RELEASE_COMPONENTS="$order" "$ticket/build-release-cohort-live.sh"
    rc=$?
    echo "prototype-model-cohort result=exit=$rc at $(date +%T)" >> "$v"
    [ "$rc" -ne 0 ] || return 0
  fi
  build_cohort prototype
}
build_prototype || exit $?
"$ticket/run-release-independence.sh"
independence=$?
echo "release-under-hold done at $(date +%T)" >> "$v"
[ "$suite" -eq 0 ] && [ "$independence" -eq 0 ]