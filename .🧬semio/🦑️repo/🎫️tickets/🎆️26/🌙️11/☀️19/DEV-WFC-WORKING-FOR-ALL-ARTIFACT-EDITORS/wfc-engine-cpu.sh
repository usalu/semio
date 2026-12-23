#!/bin/sh
# ⏱️ Builds and keeps one benchmark binary, or compares two kept binaries by user CPU time. From the repository root: wfc-engine-cpu.sh build <binary> <log> | compare <before> <after> <out>
O='profile.dev.package.semio-s-plugin-wfc-engine'
case $1 in
  build)
    SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype -- test --no-run --manifest-path "${SEMIO_WFC_MANIFEST:-✏️s/🔌️plugins/🀄️wfc/Cargo.toml}" -p semio-s-plugin-wfc-engine-job --lib --config "$O-job.opt-level=3" --config "$O-foundation.opt-level=3" > "$3" 2>&1 || exit 1
    built=$(grep -a 'Executable' "$3" | tail -1 | sed 's/.*(//; s/).*//')
    cp "$built" "$2" && echo "kept $2 from $built" ;;
  compare)
    [ -x "$2" ] && [ -x "$3" ] || { echo "missing binary" >&2; exit 1; }
    : > "$4"
    for round in 1 2 3 4 5; do
      for case in $(python3 -I -c 'import json,sys
for c in json.load(open(sys.argv[1]))["cases"]:
    print(c["id"]+":advance")
    if c.get("step"): print(c["id"]+":step")' '✏️s/🔌️plugins/🀄️wfc/⚙️engine/💼️job/🧪️tests/⏱️bench/🔣️.json'); do
        times=$(SEMIO_BENCH_ONLY=$case "$2" --ignored --nocapture --test-threads=1 solver_benchmark 2>&1 | grep -o 'median_ms= *[0-9.]*' | awk -F'=' '{ n = int(1000 / ($2 * 5 + 1)) + 1; print (n > 100 ? 100 : n) }')
        [ -f "$4.$case" ] && times=$(cat "$4.$case") || echo "$times" > "$4.$case"
        for side in before after; do
          if [ $side = before ]; then binary=$2; else binary=$3; fi
          out=$( { SEMIO_BENCH_ONLY=$case /usr/bin/time -p sh -c 'i=0; while [ $i -lt $1 ]; do "$0" --ignored --nocapture --test-threads=1 solver_benchmark; i=$((i+1)); done' "$binary" "$times"; } 2>&1 )
          echo "$round $side $case user=$(echo "$out" | awk '/^user /{print $2}') processes=$times $(echo "$out" | grep -o 'units=.*' | head -1)" >> "$4"
        done
      done
    done
    rm -f "$4".*:*
    python3 -I -c 'import sys,re,statistics,collections
rows=collections.defaultdict(list); counters={}
for line in open(sys.argv[1]):
    _,side,case,user,rest=line.split(" ",4)
    rows[case,side].append(float(user[5:])); counters[case,side]=" ".join(rest.split())
for case in dict.fromkeys(c for c,_ in rows):
    for side in ("before","after"):
        t=rows[case,side]; print(f"{case:<36} {side:<6} user_median={statistics.median(t):.2f}s min={min(t):.2f}s {counters[case,side]}")' "$4" ;;
  *) echo 'usage: wfc-engine-cpu.sh build <binary> <log> | compare <before> <after> <out>' >&2; exit 2 ;;
esac
