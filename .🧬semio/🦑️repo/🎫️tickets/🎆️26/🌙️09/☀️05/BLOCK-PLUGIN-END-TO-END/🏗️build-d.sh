#!/usr/bin/env bash
# 🏗️ Site D in one chain: partial guest rebuild, descriptor, entry type-check and site, each under a capacity grant. The guest step is followed by its status file, not by the wrapper's exit.
T=$(cd "$(dirname "$0")" && pwd); E=/private/tmp/claude-501/s/068211072079/scratchpad/evidence-d; quiet='^\[capacity\]\|^Run\|repo\]\|position\|\[scheduler\]'
export SEMIO_LANGUAGE=en
rm -f "$E/guest-build.status"; : > "$E/guest-grant.log"
python3 -u "$T/🏗️guest-d-grant.py" > /dev/null 2>&1 &
grant=$!
until grep -q '^build exit' "$E/guest-build.status" 2>/dev/null; do kill -0 $grant 2>/dev/null || break; sleep 10; done
grep -q '^build exit 0 ' "$E/guest-build.status" || { echo "GUEST FAILED: $(cat "$E/guest-build.status" 2>/dev/null)"; grep -a -A12 '^error' "$E/guest-build.log" | head -40 | cut -c1-300; exit 1; }
echo "GUEST $(cat "$E/guest-build.status"); units compiled: $(grep -a -c Compiling "$E/guest-build.log")"
python3 -u "$T/🏗️run-granted.py" 2048 -- "$T/🏗️descriptor-d.sh" 2>&1 | grep -v "$quiet"; [ "${PIPESTATUS[0]}" = 0 ] || { echo "DESCRIPTOR FAILED"; exit 1; }
python3 -u "$T/🏗️run-granted.py" 2300 -- "$T/🏗️type-check-d.sh" 2>&1 | grep -v "$quiet"
python3 -u "$T/🏗️run-granted.py" 2300 -- "$T/🏗️site-d.sh" 2>&1 | grep -v "$quiet"; echo "CHAIN END ${PIPESTATUS[0]}"
