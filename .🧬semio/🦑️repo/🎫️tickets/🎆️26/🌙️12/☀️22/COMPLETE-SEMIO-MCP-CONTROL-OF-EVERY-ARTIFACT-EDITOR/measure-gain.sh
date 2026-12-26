#!/bin/sh
# 📈️ The plugin build's gain on a cold open in one run, beside the recorded numbers of note `batch`: sh measure-gain.sh <model manifest> <gateway> <catalog> [edits…].
# One table: load units, seconds in the load and seconds of history_get per edit count; written to 🗑️generated/measure/gain/table.md. Run it alone on the machine.
T="$(cd "$(dirname "$0")" && pwd)"; ROOT=/Users/ueli/Documents/semio; G="$T/🗑️generated"; O="$G/measure/gain"; mkdir -p "$O"
export SOAK_MODELS="$1" SOAK_CATALOG="$3" OPEN_LIMIT_MS=2400000 SEMIO_LOAD_TRACE=1
gateway="$2"; shift 3
printf '| edits | before: units, load s, history_get s | after: units, load s, history_get s | load average after |\n|---|---|---|---|\n' > "$O/table.md"
for k in ${*:-0 1 7 32}; do
  case $k in 0) before="1110, 3.5, 8.5";; 1) before="1911, 5.4, 10.2";; 7) before="9007, 34.2, 39.0";; 32) before="76257, 349.6, 355.2";; *) before="-";; esac
  answer="$(node "$T/load-series/open.mjs" "$G/store-cuts/cut$k" "$O/open$k" "$gateway" 2>&1 | grep '^history_get')"
  split="$(python3 "$T/digest-split.py" "$O/open$k/server.log")"
  after="$(printf '%s\n%s\n' "$split" "$answer" | python3 -c 'import re,sys;t=sys.stdin.read();u=re.search(r"(\d+) units, ([\d.]+) s in the load",t);h=re.search(r"history_get ([\d.]+)s (\S+)",t);print((u.group(1)+", "+u.group(2) if u else "-, -")+", "+(h.group(1)+("" if h.group(2)=="ok" else " "+h.group(2)) if h else "-"))')"
  echo "| $k | $before | $after | $(sysctl -n vm.loadavg) |" >> "$O/table.md"
done
cat "$O/table.md"
