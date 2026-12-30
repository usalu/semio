#!/bin/sh
# 🛰️ Runs one test file of a stage on a worker, no hub slot: sh on-worker.sh <log name> <stage> <test file>. Exit 0 only when a worker judged it green with more than no case.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️27/FAST-LANDINGS-AND-TESTS"; O="$T/🗑️generated/$1.log"; cd /Users/ueli/Documents/semio || exit 2
python3 -I - "$T" "$3" <<'P' || { echo "REFUSED: on the list of tests nobody starts on a worker, or the list could not be read / ABGELEHNT"; exit 75; }
import importlib.util,sys
T,file=sys.argv[1:];s=importlib.util.spec_from_file_location('c',T+'/check-banned.py');m=importlib.util.module_from_spec(s);s.loader.exec_module(m)
S=T.rsplit('/',2)[0]+'/☀️17/SATURATE-WORK-FLEET-WITH-REMOTE-EXECUTION-AND-REMOTE-CACHE/banned-tests.md'
banned,_=m.real_paths(m.banned_rows(open(S,encoding='utf8').read()),m.repo_files());assert len(banned)>=14;sys.exit(1 if file in banned else 0)
P
TRIAL_SECONDS=1200 SEMIO_REPO_SELF_REINSTALL=off repo capacity run --memory=512 -- "$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1)" "$T/remote-stage-trial.ts" "$2" "$3" > "$O" 2>&1
grep -oE '\{"kind":.*' "$O" | tail -1 | cut -c1-1700; grep -oE 'CASES .*' "$O" | tail -1 | cut -c1-300
grep -q '"kind":"verdict".*"passed":true' "$O" && grep -qE 'CASES .* passed pass [1-9][0-9]* fail 0 ' "$O"
