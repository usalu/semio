#!/bin/bash
# Downloads the crates that new dependencies need into the isolated store, then refreshes and lands every stale Cargo.lock from the same stage. Usage: fetch-then-lock.sh <stage> [workspace...]. Coordinator only.
cd "$(dirname "$0")" && T="$PWD" && cd "$(git rev-parse --show-toplevel)" || exit 1
stage="$1"; shift
lock="$T/🗑️generated/locks.running"
mkdir "$lock" 2>/dev/null || { echo "already running"; exit 75; }
trap 'rmdir "$lock"' EXIT
export SEMIO_LANGUAGE=en
run() { repo stage cargo "$stage" --store=isolated --configuration=prototype -- "$@"; }
for workspace in "$@"; do
  run update --workspace --manifest-path "$workspace/Cargo.toml" &&
    run metadata --format-version=1 --manifest-path "$workspace/Cargo.toml" > "$T/🗑️generated/metadata.json"
  echo "## $workspace: status $?"
done
repo stage lock "$stage" --stale; verdict=$?
repo land check "$stage" &&
repo land "$stage" --rebase --title="Refresh stale Cargo locks after importer and exporter dependencies" || exit 1
exit "$verdict"
