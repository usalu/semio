#!/bin/bash
# 🏗️ Builds the 13 components and serves one procedural playground: bridges crates that have not arrived, brings the hub lock up to date, starts, marks the moment the frozen source snapshot exists, and starts again when a run ended only for lack of memory or because a file was still on its way.
# Usage: start-build.sh <variant> <log>
set -u
ticket="$(cd "$(dirname "$0")" && pwd)"
cd "$ticket/../../../../../../.." || exit 1
variant="$1"; log="$2"; generation=1
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_REPO_SELF_REINSTALL=off SEMIO_OFFLOAD=never SEMIO_HOST_CAPACITY_PRIORITY=interactive SEMIO_SOURCE_SNAPSHOT_OWNER=$$
runs="$ticket/🗑️generated/start-build.pids"; mkdir -p "$runs"; : > "$runs/$$"; trap 'rm -f "$runs/$$"' EXIT
another_run_alive() {
  local file pid
  for file in "$runs"/*; do
    pid="${file##*/}"
    [ "$pid" != "$$" ] && kill -0 "$pid" 2>/dev/null && return 0
  done
  return 1
}
for attempt in $(seq 1 12); do
  if [ ! -e "$ticket/🗑️generated/snapshot-taken" ]; then
    for round in $(seq 1 30); do
      [ ! -e "$ticket/restore-draw.sh" ] || bash "$ticket/restore-draw.sh" >> "$log" 2>&1
      python3 -I "$ticket/bridge-crates.py" "$PWD" >> "$log"
      repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$PWD/🌎️hub/Cargo.toml" > "$log.lock" 2>&1 && break
      python3 -I "$ticket/bridge-crates.py" "$PWD" inherit "$log.lock" >> "$log" 2>&1; bridged=$?
      [ $bridged = 3 ] && exit 3
      [ $bridged = 0 ] || { echo "lock not resolved $(date +%T), round $round" >> "$log"; sleep 30; }
    done
  fi
  if [ ! -e "$ticket/🗑️generated/snapshot-taken" ]; then
    for workspace in "✏️s/🔌️plugins/🌊️flow/🧩️extensions"/*/ "✏️s/🔌️plugins/📖️playbook/🧩️extensions"/*/; do
      [ -e "$workspace/Cargo.toml" ] || continue
      repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$PWD/${workspace}Cargo.toml" > "$log.lock" 2>&1 < /dev/null || echo "lock not resolved $(date +%T) $workspace" >> "$log"
    done
  fi
  another_run_alive || repo service host stop > /dev/null 2>&1
  [ -e "$ticket/🗑️generated/snapshot-taken" ] || [ ! -e "$ticket/restore-draw.sh" ] || bash "$ticket/restore-draw.sh" >> "$log" 2>&1
  export SEMIO_SOURCE_SNAPSHOT_STEP="component-build-$$-$generation"
  unset SEMIO_OWNED_SOURCE_SNAPSHOT
  kept="$(cat "$ticket/🗑️generated/snapshot-taken" 2>/dev/null)"
  if [ -n "$kept" ] && [ -e "$kept/🌎️hub/Cargo.lock" ]; then export SEMIO_OWNED_SOURCE_SNAPSHOT="$kept"; mkdir -p "${kept%/*}/.holders/${kept##*/}"; : > "${kept%/*}/.holders/${kept##*/}/$$"; echo "CONTINUE on $kept" >> "$log"; fi
  resolved="$ticket/🗑️generated/locks-resolved-${kept##*/}"
  if [ -n "${SEMIO_OWNED_SOURCE_SNAPSHOT:-}" ] && [ ! -e "$resolved" ]; then
    repo capacity run --memory=600 --cpu=2 -- python3 -I "$ticket/lock-gate.py" "$kept" > "$log.gate" 2>&1
    status=$?
    cat "$log.gate" >> "$log"
    if [ $status = 0 ]; then : > "$resolved"
    elif [ $status = 75 ] || grep -q "Capacity execution failed" "$log.gate"; then sleep 30; continue
    else echo "BLOCKED $(date +%T): a lock of the snapshot is refused, see [lock-gate] above" >> "$log"; exit 3; fi
  fi
  described="$ticket/🗑️generated/described-${kept##*/}"
  if [ -n "${SEMIO_OWNED_SOURCE_SNAPSHOT:-}" ] && [ ! -e "$described" ]; then
    echo "DESCRIBE $(date +%T) on $kept" >> "$log"
    repo capacity run --memory=2048 --cpu=3 -- repo ./📜️script.ts components describe flow-extension-bim flow-extension-brep flow-extension-draw flow-extension-list procedural --profile prototype --snapshot-root "$kept" > "$log.describe.$attempt" 2>&1
    status=$?
    echo "DESCRIBE exit $status $(date +%T)" >> "$log"
    if [ $status = 0 ]; then : > "$described"
    elif [ $status = 75 ] || grep -qE "NOT RUN \(capacity|Capacity execution failed|host warden cancelled|exit status: 75|cannot be granted and no fleet placement|preparation-custody-changed|TOML Parse error|CargoLockRefused|failed to load manifest" "$log.describe.$attempt"; then sleep 30; continue
    else exit $status; fi
  fi
  built="$ticket/🗑️generated/built-${kept##*/}"
  if [ -n "${SEMIO_OWNED_SOURCE_SNAPSHOT:-}" ] && [ ! -e "$built" ]; then
    echo "COMPONENTS $(date +%T) on $kept" >> "$log"
    spare="$(repo capacity status --language=en 2>/dev/null | sed -nE 's/.*floor [0-9]+ MB, (-?[0-9]+) MB spare.*/\1/p' | head -1)"
    grant=2048; [ "${spare:-0}" -ge 3500 ] && grant=3328
    echo "GRANT $grant MB, spare ${spare:-unknown} MB" >> "$log"
    repo capacity run --memory=$grant --cpu=3 -- repo ./📜️script.ts components describe procedural flow playbook playbook-module-procedural flow-extension-bim flow-extension-brep flow-extension-dictionary flow-extension-draw flow-extension-list flow-extension-logic flow-extension-math flow-extension-primitive flow-extension-text --profile prototype --snapshot-root "$kept" > "$log.components.$attempt" 2>&1
    status=$?
    echo "COMPONENTS exit $status $(date +%T)" >> "$log"
    if [ $status = 0 ]; then : > "$built"
    elif [ $status = 75 ] || grep -qE "NOT RUN \\(capacity|Capacity execution failed|host warden cancelled|exit status: 75|cannot be granted and no fleet placement|preparation-custody-changed|TOML Parse error|CargoLockRefused|failed to load manifest" "$log.components.$attempt"; then sleep 30; continue
    else exit $status; fi
  fi
  echo "START $(date +%T) attempt $attempt" >> "$log"
  repo ./📜️script.ts dev playground "$variant" react prototype > "$log.run.$attempt" 2>&1 &
  build=$!
  while kill -0 $build 2>/dev/null; do
    if [ ! -e "$ticket/🗑️generated/snapshot-taken" ]; then
      root="$(sed -nE 's/.*\[snapshot\] (run source|source root) (.*) digest .*/\2/p' "$log.run.$attempt" | head -1)"
      if [ -n "$root" ] && [ -e "$root/🌎️hub/Cargo.lock" ]; then echo "$root" > "$ticket/🗑️generated/snapshot-taken"; echo "SNAPSHOT $(date +%T) $root" >> "$log"; fi
    fi
    sleep 5
  done
  wait $build; status=$?
  echo "EXIT $status $(date +%T) attempt $attempt" >> "$log"
  grep -qE "NOT RUN \(capacity|host warden cancelled|exit status: 75|cannot be granted and no fleet placement|preparation-custody-changed|unresolved-module|Cannot find module|has no manifest|--locked was passed|Run the lock operation once|failed to load manifest" "$log.run.$attempt" || exit $status
  if [ $status != 75 ] && ! grep -qE "NOT RUN \(capacity|host warden cancelled|exit status: 75|cannot be granted and no fleet placement|preparation-custody-changed|TOML Parse error|CargoLockRefused|failed to load manifest" "$log.run.$attempt"; then another_run_alive || rm -f "$ticket/🗑️generated/snapshot-taken"; generation=$((generation + 1)); fi
  sleep 30
done
exit 1
