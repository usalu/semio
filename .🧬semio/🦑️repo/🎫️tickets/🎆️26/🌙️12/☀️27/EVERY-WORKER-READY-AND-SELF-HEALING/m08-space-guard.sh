#!/bin/zsh
# Stops our reading of m08 below 5 GiB free there. Asked every 10 minutes.
cd /Users/ueli/Documents/semio; while pgrep -f "m08-second.sh" >/dev/null; do g=$(SEMIO_REPO_SELF_REINSTALL=off timeout 90 repo fleet mesh call g1-m08 status --json --language=en 2>/dev/null | python3 -I -c "
import sys,json
t=sys.stdin.read()
try: print(round(json.JSONDecoder().raw_decode(t[t.index('{\"'):])[0]['result']['diskFreeBytes']/2**30,1))
except Exception: print(-1)"); echo "$(date +%T) m08 free $g GiB"; if [ "${g%.*}" -ge 0 ] && [ "${g%.*}" -lt 5 ]; then for x in b0 b1 c; do touch ~/.local/share/semio/m08-unpublished-part-$x-2026-12-29/STOP ~/.local/share/semio/m08-listing-c-2026-12-29/STOP; done; echo "STOPPED our reading"; exit 1; fi; sleep 600; done; echo "m08-second.sh ended"
