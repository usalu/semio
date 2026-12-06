#!/bin/sh
ticket=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$ticket/../../../../../../.." && pwd)
cd "$root" || exit 1
mkdir -p "$ticket/🗑️generated"
name="release-replay-$(date +%H%M%S)"
echo "$name" > "$ticket/release-replay.name"
SEMIO_OFFLOAD=never SEMIO_UNIT_CACHE_REMOTE=off SEMIO_COMPILER_PARALLELISM=1 NATIVE_EXEC_TARGET=workspace:components \
NORM_PLAY_REPLAY_PROFILE=release NORM_PLAY_REPLAY_COHORT=full NORM_PLAY_REPLAY_JOINT=1 NORM_PLAY_REPLAY_LOG="$name" \
 repo "$ticket/verify-norm-replay-workflow.ts" "$root/.cache/s/7474e93ae456" browser din4108 din16798 din18599 en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 iso16757 vdi3805 > "$ticket/release-replay.log" 2>&1
echo "$name exit=$? at $(date +%T)" >> "$ticket/acceptance-verdict.txt"
