#!/bin/sh
# 🔁️ Judges a light run anew whose ONLY reason for OFFICIAL no was "live moved under the copy" (runs that ended between 20:01 and 20:12 on 30 December): compares only the files the tests load. The copy must still be the one of that run. Usage: judge-again.sh <stage name> <log of the run> <test file>...
T="$(cd "$(dirname "$0")" && pwd -P)"; S="$1"; L="$2"; shift 2; W="$HOME/.local/share/semio/bounded-mirrors/$S"; D="$HOME/.local/share/semio/$S"
[ "$(grep '^OFFICIAL' "$L" | tail -1 | sed 's/.*| //')" = "live moved under the copy" ] || { echo "another reason, or no verdict: $(grep '^OFFICIAL' "$L" | tail -1)"; exit 2; }
began=$(stat -f %B "$W") || exit 2; [ "$(stat -f %m "$L")" -ge "$began" ] || { echo "the copy is newer than the run"; exit 2; }
list=$(mktemp "${TMPDIR:-/tmp}/loaded.XXXXXX"); export LOADED_LIST="$list"; printf '%s\0' "$@" | xargs -0 -n 7 python3 -I "$T/leaves-the-copy.py" --stage="$D" "$W" || exit 7
if python3 -I "$T/copy-still-live.py" "$D" "$W" "$((began-30))" "$list"; then echo "OFFICIAL yes (judged again $(date +%T)) | $S | $# files"; else echo "OFFICIAL no | $S | live moved in a loaded file"; exit 1; fi
