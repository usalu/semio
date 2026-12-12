#!/usr/bin/env bash
# Samples the apply queue of this worktree every 3 minutes (read-only load of state.ckp + state.wal).
cd "$(dirname "$0")"
for i in $(seq 1 12); do bun queue-size.ts >> "🗑️generated/drain-after.jsonl" 2>&1; sleep 180; done
