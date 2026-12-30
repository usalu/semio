#!/bin/zsh
# Waits until a worker has enough free space (asked every ten minutes), then lists it and saves its likely own edits. Reads the worker only. Usage: wait-then-list.sh <m08> <GiB> <day in December>
T="${0:A:h}"; cd /Users/ueli/Documents/semio || exit 2
while :; do g=$(SEMIO_REPO_SELF_REINSTALL=off timeout 90 repo fleet mesh call g1-$1 status --json --language=en 2>/dev/null | python3 -I -c "
import sys,json
t=sys.stdin.read()
try: print(int(json.JSONDecoder().raw_decode(t[t.index('{\"'):])[0]['result']['diskFreeBytes']/2**30))
except Exception: print(-1)"); echo "$(date +%T) g1-$1 free $g GiB"; [ "$g" -ge "$2" ] && break; sleep 600; done
exec zsh "$T/fresh-pass.sh" $1 $3
