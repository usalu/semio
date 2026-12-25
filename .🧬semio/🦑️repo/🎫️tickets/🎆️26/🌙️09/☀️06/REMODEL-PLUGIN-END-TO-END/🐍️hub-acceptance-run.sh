#!/bin/sh
# 🤝️ The two-person Hub acceptance in the playground copy: describe, os-hub, dev hub, playground, browser journey.
# Usage (repo root): sh <this file> [--check]. SEMIO_ACCEPTANCE_FROM=describe|os-hub|hub resumes,
# SEMIO_ACCEPTANCE_PACKAGES (space,remodel) are in the Hub catalogue, SEMIO_ACCEPTANCE_DESCRIBE (space) are described first,
# SEMIO_ACCEPTANCE_KIND (3d.remodeling) is the document kind; another kind runs the shared journeys only.
# SEMIO_ACCEPTANCE_UNTIL=os-hub ends after the release build, =api after the checks without a browser, SEMIO_ACCEPTANCE_JOBS sets the compiler jobs (1),
# SEMIO_ACCEPTANCE_LOCALES="en de" repeats both journeys (editors, then a Spectator), the first failure ends the run and keeps the server logs, SEMIO_DISK_FLOOR_GB stops everything below that much free disk.
ticket="$(cd "$(dirname "$0")" && pwd)"
live="$(cd "$ticket/../../../../../../.." && pwd)"
out="$ticket/🗑️generated"
bun=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
copy="${SEMIO_PLAYGROUND_COPY:-$HOME/.rb/pg}"
floor="${SEMIO_DISK_FLOOR_GB:-10}"
from="${SEMIO_ACCEPTANCE_FROM:-describe}"
packages="${SEMIO_ACCEPTANCE_PACKAGES:-space,remodel}"
describe="${SEMIO_ACCEPTANCE_DESCRIBE:-space}"
kind="${SEMIO_ACCEPTANCE_KIND:-3d.remodeling}"
hub=http://127.0.0.1:8787
remodel="✏️s/🔌️plugins/📸️remodel"
journey="$remodel/🧪️tests/🌐️browser/🧭️journey/🟦️.ts"
dev="🧰️framework/🛍️products/💻️os/🔨️modules/🧑‍💻dev"
people="$dev/🧪️tests/👥️two-human"
export PATH="$(dirname "$bun"):$PATH" SEMIO_WORKSPACE_ROOT="$copy" BUN_RUNTIME_TRANSPILER_CACHE_PATH=0 SEMIO_LANGUAGE=en
export SEMIO_UNIT_CACHE_REMOTE=off SEMIO_FLEET_FETCH=off SEMIO_REPO_SELF_REINSTALL=off SEMIO_DEV_STALE_COMPONENT_POLICY=refuse SEMIO_VITE_HMR=0 SEMIO_MACHINE_STATE_DIRECTORY=/Volumes/SemioBuild/state
. "$ticket/🐍️build-store.sh"
export SEMIO_BUILD_MODE=release CARGO_BUILD_JOBS="${SEMIO_ACCEPTANCE_JOBS:-1}" SEMIO_BUILD_PARALLEL="${SEMIO_ACCEPTANCE_JOBS:-1}" SEMIO_COMPILER_PARALLELISM="${SEMIO_ACCEPTANCE_JOBS:-1}" SEMIO_DISK_FLOOR_GB="$floor"

[ -f "$live/$journey" ] && [ -f "$copy/📜️script.ts" ] || { echo "live root or playground copy not found"; exit 2; }
[ "$1" = --check ] && { echo "live $live"; echo "copy $copy"; echo "floor ${floor} GB, free $(df -g / | awk 'NR==2 {print $4}') GB"; "$bun" "$ticket/🐍️hub-preflight-copy.ts" "$copy" "$packages"; exit; }

mkdir -p "$out"
for file in "$journey" "$remodel/🧪️tests/🌐️browser/🟦️.ts" "$remodel/🧪️tests/🌐️browser/📋️report/🟦️.ts" "$people/🟦️.ts" "$people/🧭️journeys/🟦️.ts" "$people/🧩️opened/🟦️.ts" "$people/🧩️opened/🔒️adapter/🟦️.ts" "$people/🧩️opened/🧬️schema/📏️policy.json" "$dev/🧪️tests/🧮️program-matrix/🟦️.ts" "$dev/🧪️tests/🧫️fixtures/🧮️program-matrix.json"; do
  cp "$live/$file" "$copy/$file" || exit 2
done
cd "$copy" || exit 2

free() { df -g / | awk 'NR==2 {print $4}'; }
tree() { for child in $(pgrep -P "$1"); do tree "$child"; done; echo "$1"; }
servers=""
stop() { for pid in $servers; do kill -TERM $(tree "$pid") 2>/dev/null; done; servers=""; }
trap stop EXIT
trap 'exit 130' INT TERM
say() { echo "[acceptance $(date '+%T'), $(free) GB free] $1"; }
guard() { [ "$(free)" -ge "$floor" ] || { say "disk below ${floor} GB, stopping"; exit 4; }; }

# 🧠️ room: waits until 5 GB of memory and 3 GB of disk above the floor are really free, as the component script does; the host's own guard still decides.
room() {
  until [ "$(free)" -ge $((floor + 3)) ] && [ "$(vm_stat | awk '/page size of/ {size=$8} /Pages (free|inactive|purgeable)/ {gsub("\\.", "", $NF); pages+=$NF} END {print int(pages*size/1048576)}')" -ge 5120 ]; do
    [ -n "$told" ] || { say "waiting for 5 GB of free memory and $((floor + 3)) GB of disk"; told=1; }
    sleep 20
  done
  told=""
}
refused='ParentComponentGrowthUnattainable|cannot be granted|not enough free memory for|low-memory guard'
# ⏳️ guarded <log> <command…>: one step, stopped with its own process tree when the disk floor is reached and repeated when the host had no memory for it.
guarded() {
  log="$1"; shift
  while :; do
    room; guard
    nice -n 15 "$@" > "$out/$log" 2>&1 &
    step=$!; servers="$servers $step"
    while kill -0 "$step" 2>/dev/null; do guard; sleep 20; done
    wait "$step" && return
    code=$?
    if tail -60 "$out/$log" | grep -Eq "$refused"; then say "no memory for the step, trying again (exit $code)"; sleep 60; continue; fi
    say "step failed, see $out/$log"; exit 1
  done
}

# 📡️ serve <log> <ready pattern> <command…>: a server that stays up until this script ends.
serve() {
  log="$1"; ready="$2"; shift 2; guard
  "$@" > "$out/$log" 2>&1 &
  server=$!; servers="$servers $server"
  until grep -Eq "$ready" "$out/$log"; do
    kill -0 "$server" 2>/dev/null || { grep -Eq "$ready" "$out/$log" && break; say "server ended before it was ready, see $out/$log"; exit 1; }
    guard; sleep 10
  done
}

if [ "$from" = describe ]; then
  say "describe $describe"
  guarded space-describe.log "$bun" ./📜️script.ts components describe $describe --profile release --facet browser
  from=os-hub
fi
if [ "$from" = os-hub ]; then
  say "build os-hub"
  guarded os-hub-step.log sh "$ticket/🐍️build-os-hub.sh"
fi
[ "$SEMIO_ACCEPTANCE_UNTIL" = os-hub ] && { say "os-hub is built"; exit 0; }
"$bun" "$ticket/🐍️hub-preflight-copy.ts" "$copy" "$packages" > "$out/hub-preflight.log" 2>&1
if grep -q 'refused\|MISSING\|error' "$out/hub-preflight.log"; then cat "$out/hub-preflight.log"; exit 1; fi

control="$out/hub-control"
# 🔁️ restart <graceful|crash> <n>: ends the Hub as told and waits until its nth start on the same data is ready.
restart() {
  say "restart of the Hub ($1)"
  echo "$1" > "$control/restart"
  until grep -q "\[hold-hub\] ready $2 " "$out/dev-hub.log"; do kill -0 "$holder" 2>/dev/null || { say "the Hub did not come back, see $out/dev-hub.log"; exit 1; }; sleep 2; done
}
# 🧪️ api <before|after> <n>: the checks without a browser.
api() {
  "$bun" "$ticket/🐍️hub-api-probe.ts" "$1" "$hub" "$kind" "$out/hub-api-state.json" > "$out/hub-api-$2.log" 2>&1
  result=$?; cat "$out/hub-api-$2.log"
  [ "$result" = 0 ] || { say "API checks failed, see $out/hub-api-$2.log and $out/dev-hub.log"; exit 1; }
}
say "Hub (builds the trusted catalogue)"
serve dev-hub.log '\[hold-hub\] ready 1 ' "$bun" "$ticket/🐍️hold-hub.ts" "$control" "$packages" 8787
holder="$server"
capability="$(sed -n 's/^.*\[hold-hub\] ready 1 .*; admin capability in //p' "$out/dev-hub.log" | head -1)"
[ -f "$capability" ] || { say "no admin capability file"; exit 1; }
say "API checks"
api before 1
restart graceful 2
api after 2
restart crash 3
api after 3
[ "$SEMIO_ACCEPTANCE_UNTIL" = api ] && { say "API checks passed"; exit 0; }

say "playground"
guarded playground-session.log "$bun" "$ticket/🐍️publish-session.ts" remodel-hub
S_HUB_URL="$hub" serve playground.log '\[dev\] (serving remodel-hub|remodel-hub release is already served) .* at http' "$bun" ./📜️script.ts dev playground remodel-hub react release --serve-existing
origin="$(sed -n 's/^.*\[dev\] serving remodel-hub .* at \(http[^ ]*\).*$/\1/p' "$out/playground.log" | head -1)"
if grep -q '\[excluded\]' "$out/playground.log"; then say "a component is excluded from the playground"; grep '\[excluded\]' "$out/playground.log"; exit 1; fi
[ -n "$origin" ] || origin="$(sed -n 's/^.*remodel-hub release is already served .* at \(http[^ ]*\).*$/\1/p' "$out/playground.log" | head -1)"

"$bun" "$ticket/🐍️served-components.ts" "$origin" "$copy" 🪐️space,📸️remodel || { say "the playground serves a component that is not the published one"; exit 1; }

# 🧾️ keep <name>: the server logs of one journey beside its report.
keep() { for log in dev-hub playground; do cp "$out/$log.log" "$out/$1/$log.log"; done; }
# 🧭️ journey <name> <package folder> <command…>: ends the run at the first failure.
journey() {
  name="$1"; package="$2"; shift 2; guard
  mkdir -p "$out/$name"
  say "browser journey $name"
  (cd "$package" && "$bun" ./📜️script.ts "$@" --hub "$hub" --serve "$origin" --kinds "$kind" --admin-capability "$capability" --out "$out/$name") > "$out/acceptance-$name.log" 2>&1
  result=$?
  keep "$name"
  tail -40 "$out/acceptance-$name.log"
  [ "$result" = 0 ] || { say "journey $name failed, reports, pictures and server logs in $out/$name"; exit 1; }
}
for locale in ${SEMIO_ACCEPTANCE_LOCALES:-en}; do
  if [ "$kind" = 3d.remodeling ]; then journey "a-$locale" "$remodel/📦️packages/🟦️typescript" browser-acceptance --journey edit --locale "$locale"
  else for name in edit cross-undo reconnect; do journey "$name-$locale" "$dev/📦️packages/🟦️typescript" verify two-human --journey "$name" --locale "$locale"; done; fi
  journey "v-$locale" "$dev/📦️packages/🟦️typescript" verify two-human --journey viewer --locale "$locale"
done
say "journeys passed; reports and pictures in $out"
