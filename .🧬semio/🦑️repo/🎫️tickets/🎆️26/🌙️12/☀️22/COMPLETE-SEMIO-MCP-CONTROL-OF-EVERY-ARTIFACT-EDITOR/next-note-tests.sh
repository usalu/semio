#!/bin/bash
# 🗒️ Checks the unit tests of note from .cache/native-mcp/live-next in one build turn, detached: bash next-note-tests.sh <label>. The Cargo home here lacks three crates that only other tests of the note workspace use; a lock without them and an empty stand-in for comrak let Cargo resolve. The source's own lock is put back at the end. Log: 🗑️generated/live-tree/next/<label>-host.log.
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio || exit 1
G="$T/🗑️generated/live-tree"; O="$G/next"; C="$PWD/.cache/native-mcp"; W="$C/live-next/✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note"
export NATIVE_FIRST=1 NATIVE_NEXT="${NATIVE_NEXT:-1}" NATIVE_SOURCE="$C/live-next" NATIVE_MEMORY="${NATIVE_MEMORY:-3072}"
if [ "$1" != --inside ]; then rm -f "$O/$1.done"; while :; do NATIVE_HOLD_MEMORY=1536 sh "$T/native-cargo.sh" --hold bash "$T/next-note-tests.sh" --inside "$1"; code=$?; [ "$code" -eq 2 ] && [ ! -f "$O/$1.done" ] || exit "$code"; echo "$(date +%T) no memory for this round, the turn is given back, again in 90 s" >&2; sleep 90; done; fi
! head -1 "$T/report-live-tree.md" | grep -q "in use: .*gateway agent\|in use: staged files" || exit 2
kept="$(mktemp)"; cp "$W/Cargo.lock" "$kept" || exit 1
trap 'cp "$kept" "$W/Cargo.lock"; python3 "$T/next-state.py" "free: no round of the live-tree session compiles" "round $2 "' EXIT
python3 "$T/next-state.py" "in use: round $2 checks the unit tests of note"
cp "$G/note-lock.check" "$W/Cargo.lock"
sh "$T/native-cargo.sh" check --offline --keep-going --tests --manifest-path "✏️s/🔌️plugins/🗒️note/🗿️artifacts/🗒️note/Cargo.toml" -p semio-s-artifact-note-note-unit-tests --target-dir "$C/t/night" --config "build.build-dir=\"$C/b/night\"" --config "patch.crates-io.comrak.path=\"$G/stand-in/comrak\"" > "$O/$2-host.log" 2>&1
echo "host $? $(date +%T)" >> "$O/$2.done"
