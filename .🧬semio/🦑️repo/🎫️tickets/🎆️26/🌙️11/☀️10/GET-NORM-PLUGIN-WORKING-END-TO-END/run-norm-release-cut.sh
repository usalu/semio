#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd) || exit 1
root=$(cd "$ticket/../../../../../../.." && pwd) || exit 1
snapshot=${1:-}
[ "$#" -eq 1 ] && [ -d "$snapshot" ] || { echo 'Pass one retained snapshot directory' >&2; exit 2; }
snapshot=$(cd "$snapshot" && pwd -P) || exit 2
port=${RELEASE_PORT:-6053}
case "$port" in ''|*[!0-9]*) echo 'Invalid replay port' >&2; exit 2 ;; esac
[ "$port" -ge 1 ] && [ "$port" -le 65535 ] || exit 2
g="$ticket/🗑️generated"
mkdir -p "$g" || exit 1
hold="$g/HOLD-HEAVY"
owned_hold=0
if (set -C; printf '%s\n' "$$" > "$hold") 2>/dev/null; then owned_hold=1; elif [ ! -e "$hold" ]; then exit 1; fi
cleanup() { if [ "$owned_hold" -eq 1 ] && [ "$(cat "$hold" 2>/dev/null)" = "$$" ]; then rm -f "$hold"; fi; }
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
cd "$root" || exit 1
export RELEASE_NATIVE_OWNER=${RELEASE_NATIVE_OWNER:-1}
repo "$ticket/verify-norm-source-cohort.ts" --hold-for "$$" "$snapshot" >> "$g/release-snapshot.log" 2>&1 || exit $?
order='norm-eurocode norm norm-energy norm-eurocode-materials norm-eurocode-structural'
verdict="$g/release-verdicts.txt"
same_cut() { [ -f "$g/release-snapshot.path" ] && [ "$(cat "$g/release-snapshot.path")" = "$snapshot" ]; }
build() {
  profile=$1
  for component in $order; do
    attempt=0
    while :; do
      attempt=$((attempt+1))
      RELEASE_COMPONENT_PROFILE="$profile" RELEASE_SNAPSHOT="$snapshot" RELEASE_SNAPSHOT_OWNER=$$ RELEASE_COMPONENTS="$component" sh "$ticket/build-release-cohort-live.sh"
      rc=$?
      if [ "$rc" -eq 0 ] && ! same_cut; then echo 'Release snapshot changed during build' >&2; return 1; fi
      [ "$rc" -eq 0 ] || [ "$attempt" -ge 3 ] && break
      sleep 60
    done
    echo "$profile-component $component attempts=$attempt result=exit=$rc" >> "$verdict"
    [ "$rc" -eq 0 ] || return "$rc"
  done
}
build release || exit $?
SEMIO_OFFLOAD=never repo capacity run --memory=1792 --cpu=2 -- repo "$ticket/run-grouped-norm-replay.ts" "$snapshot" full "$port" > "$g/release-grouped-browser.log" 2>&1
browser=$?
echo "release-suite grouped done exit=$browser" >> "$verdict"
RELEASE_COMPONENT_PROFILE=prototype RELEASE_SNAPSHOT="$snapshot" RELEASE_SNAPSHOT_OWNER=$$ RELEASE_COMPONENTS="$order" sh "$ticket/build-release-cohort-live.sh"
prototype=$?
if [ "$prototype" -eq 0 ] && ! same_cut; then echo 'Release snapshot changed during prototype build' >&2; exit 1; fi
echo "prototype-model-cohort result=exit=$prototype" >> "$verdict"
if [ "$prototype" -ne 0 ]; then build prototype || exit $?; fi
same_cut || { echo 'Release snapshot changed before comparison' >&2; exit 1; }
sh "$ticket/run-release-independence.sh"
independence=$?
if ! same_cut; then independence=1; fi
echo "norm-release-cut browser=$browser independence=$independence" >> "$verdict"
[ "$browser" -eq 0 ] || exit "$browser"
exit "$independence"
