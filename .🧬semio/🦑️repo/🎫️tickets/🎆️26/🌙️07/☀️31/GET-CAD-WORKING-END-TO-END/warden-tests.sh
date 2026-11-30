#!/bin/sh
# Runs the warden and gate tests of the memory repair through the admission gate (1536 MB, 2 cores), output to the generated folder.
cd /Users/ueli/Documents/semio || exit 1
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️07/☀️31/GET-CAD-WORKING-END-TO-END"; H="🧰️framework/🔨️modules/🏃️process/🏗️build/🌡️host-capacity"; W="$H/🛡️warden/🧪️tests"
out=${1:-run}; shift 2>/dev/null
[ $# -eq 0 ] && set -- "$W/🟦️.ts" "$W/🚨️swap-churn/🟦️.test.ts" "$W/🧘️healthy-paging/🟦️.test.ts" "$W/🛟️grant-shelter/🟦️.test.ts" "$W/🧱️containment/🟦️.test.ts" "$W/🌲️tree/🟦️.test.ts"
timeout 7200 sh "$T/admit.sh" 1536 2 repo test-file --lang=en --json "$@" > "$T/🗑️generated/warden-$out.json" 2> "$T/🗑️generated/warden-$out.err"
code=$?
python3 - "$T/🗑️generated/warden-$out.json" "$T/🗑️generated/warden-$out.err" <<'P'
import json,sys,re
try: d=json.load(open(sys.argv[1]))
except Exception as e: print("no json",e); sys.exit(0)
print(d.get("counts"),d.get("status"))
for r in d["files"]: print(r["status"],r.get("pass"),r.get("fail"),r["file"][-48:])
err=open(sys.argv[2],encoding="utf-8",errors="replace").read()
for m in re.finditer(r"^(?:\[\d+/\d+ [^\]]+\] )?\(fail\) (.*)$",err,re.M): print("FAIL:",m.group(1)[:230])
P
exit $code
