#!/usr/bin/env bash
# usage: crate-split-check.sh <crate dir relative to repo> [cargo args...]; prints only compile errors, one line each
cd "/Users/ueli/Documents/semio/$1" || exit 1; shift
export RUSTC=rustc CARGO_BUILD_RUSTC=rustc RUSTC_WRAPPER= CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=/Users/ueli/.cache/semio/fleet-opt-check
timeout -s KILL 2400 cargo "${@:-check}" --offline --message-format json 2>&1 | python3 -c '
import sys,json
n=0
for line in sys.stdin:
    try:d=json.loads(line)
    except Exception:
        if line.startswith("error") or "error:" in line[:20]: print(line.strip()[:240])
        continue
    if d.get("reason")!="compiler-message":continue
    m=d["message"]
    if m["level"]!="error":continue
    sp=[s for s in m["spans"] if s["is_primary"]]
    loc=(sp[0]["file_name"].replace("../","")+":"+str(sp[0]["line_start"])) if sp else ""
    print(loc,m["message"][:200]);n+=1
print(n,"errors")
'
