#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
name="joint-release-$(date +%H%M%S)"
SEMIO_OFFLOAD=never NORM_PLAY_REPLAY_PROFILE=release NORM_PLAY_REPLAY_COHORT=structural NORM_PLAY_REPLAY_LOG="$name" \
 repo "$ticket/verify-norm-replay-workflow.ts" "$root/.cache/s/7474e93ae456" joint en1992 > "$ticket/joint-release.log" 2>&1
echo "$name exit=$? at $(date +%T)" >> "$ticket/joint-verdict.txt"
