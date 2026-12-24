#!/bin/bash
# Downloads the crates that new dependencies need into the isolated store, then refreshes every stale Cargo.lock in the same stage and copies it into the live tree. Usage: fetch-then-lock.sh <stage> [workspace...]. Coordinator only.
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
python3 "$T/apply-locks.py" "$stage"
exit "$verdict"
