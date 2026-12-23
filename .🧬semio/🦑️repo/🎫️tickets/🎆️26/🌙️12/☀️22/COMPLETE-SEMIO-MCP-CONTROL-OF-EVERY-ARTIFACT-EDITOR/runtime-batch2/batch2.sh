#!/bin/sh
# Runs inside `native-cargo.sh --hold`: the copy is only changed while no build reads it. The safe fixes of batch 2 are applied already.
cd /Users/ueli/Documents/semio || exit 1
S="$(cd "$(dirname "$0")" && pwd)"
T="$(ls -d "$PWD"/.🧬semio/🦑️repo/🎫️tickets/*26/*12/*22/COMPLETE*)"
L="$T/🗑️generated/shared"
packages=""
for p in semio-plugin-tests-12 semio-plugin-tests-12-2 semio-plugin-extension semio-plugin-host semio-plugin-host-wake semio-plugin-host-post-turn-relay semio-plugin semio-os-shell semio-os-kernel-db-io-driver semio-os-kernel-db-storage-log semio-os-kernel-db-storage-sqlite semio-os-kernel-db-storage-memory; do packages="$packages $p"; done
python3 "$S/fix-read-state.py" || exit 1
python3 "$T/runtime-preview/add-law.py" || echo "PREVIEW LAW NOT ADDED"
python3 "$S/probe2.py"
rm -rf "$S/risky-backup"
python3 "$S/apply.py" risky || { python3 "$S/apply.py" undo; rm -rf "$S/risky-backup"; echo "SIZE CHANGES LEFT OUT: they did not apply"; }
run() { NATIVE_FIRST=1 python3 "$T/test-each.py" runtime-batch --limit=420 $packages; }
# True when a compile error of the log points into a file the size changes touch.
sizes_broke() { [ -d "$S/risky-backup" ] && python3 - "$S/risky-backup/index.json" "$1" <<'PY'
import json,re,sys
touched=[p.split('/.cache/native-mcp/src/')[-1].split('/Documents/semio/')[-1] for p in json.load(open(sys.argv[1]))]
text=re.sub(r'\x1b\[[0-9;]*m','',open(sys.argv[2],encoding='utf8',errors='replace').read())
blocks=re.findall(r'^error(?:\[E\d+\])?: .*?\n\s*--> (.+?):\d+:\d+',text,re.M|re.S)
hit=[b for b in blocks if any(b.endswith(t) or t.endswith(b) for t in touched)]
print('\n'.join(sorted(set(hit))[:8]))
sys.exit(0 if hit else 1)
PY
}
leave_out() { python3 "$S/apply.py" undo; rm -rf "$S/risky-backup"; echo "SIZE CHANGES LEFT OUT: $1"; }
run; code=$?
if sizes_broke "$L/runtime-batch.log"; then leave_out "a compile error is in a file they touch (first run kept in runtime-batch-sizes.log)"; cp "$L/runtime-batch.log" "$L/runtime-batch-sizes.log"; run; code=$?; fi
NATIVE_FIRST=1 sh "$T/native-cargo.sh" check --offline --keep-going --manifest-path "🌎️hub/Cargo.toml" -p semio-hub-trusted-catalog >"$L/runtime-hub.log" 2>&1
hub=$?
if [ $hub -eq 0 ]; then echo "hub crate semio-hub-trusted-catalog checks"
elif sizes_broke "$L/runtime-hub.log"; then leave_out "they break the hub crate"; run; code=$?
else echo "hub check fails outside the size changes, so native-query.rs may be unchecked (runtime-hub.log)"; fi
python3 "$S/probe2.py" revert
exit $code
