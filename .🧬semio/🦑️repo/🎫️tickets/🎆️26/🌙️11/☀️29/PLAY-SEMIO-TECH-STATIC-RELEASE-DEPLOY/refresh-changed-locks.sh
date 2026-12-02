#!/bin/sh
# 🔒 Preflight before a build attempt: probes Cargo workspaces with `cargo update --workspace --locked --offline` and refreshes the stale ones, through `refresh-stale-locks.sh --one`, in parallel.
# Usage: sh refresh-changed-locks.sh <repo-root> [jobs] [all|hot]
#   all: every workspace outside ticket folders (about 13 min); hot: the plugin extension workspaces and the hub, whose locks go stale together when a shared path dependency changes (about 2 min).
set -u
ROOT=$1
JOBS=${2:-8}
SCOPE=${3:-hot}
SELF_DIR=$(cd "$(dirname "$0")" && pwd)
cd "$ROOT" || exit 1
git ls-files -z -- '*Cargo.lock' | xargs -0 -n1 dirname | grep -v '^\.🧬semio/' | if [ "$SCOPE" = all ]; then cat; else grep -E '^(✏️s/🔌️plugins/[^/]+/🧩️extensions/[^/]+|🌎️hub)$'; fi | tr '\n' '\0' | xargs -0 -P "$JOBS" -n1 sh "$SELF_DIR/refresh-stale-locks.sh" --one | grep -v '^current '
