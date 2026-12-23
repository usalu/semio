#!/bin/zsh
# 🏁️ The pass over the next component in the coordinator's order. `zsh xlsx-merged4.sh prepare` takes the sources of features-large into the served copy and
# publishes merged-4.wasm; then start `zsh pane-serve.sh ./pane-run.env.sh` in a terminal tab; then `zsh xlsx-merged4.sh <step>` for memory, filter, chart,
# formats, touch, chain, speed, one browser at a time. Logs: 🗑️generated/merged4/<step>.log.
here=${0:a:h}
repo=${here%/.🧬semio/*}
bun=$repo/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
logs="$here/🗑️generated/merged4"
mkdir -p $logs
cd $here
export OFFICE_WASM=${OFFICE_WASM:-$repo/.cache/b/tmp/xlsx-pane-wasm/merged-4.wasm}
# admit <MB> <log> <command...>: under one host capacity grant; a waiting request is put first and never ended early
admit() {
  local memory=$1 log=$logs/$2.log; shift 2
  [[ -n ${TURN:-} ]] && { "$@" > $log 2>&1; return; }
  repo --language=en capacity run --memory=$memory -- "$@" > $log 2>&1 &
  local run=$! waited=0 put=""
  while kill -0 $run 2>/dev/null; do
    local ids=($(repo --language=en capacity status 2>/dev/null | awk -v run="$run," '$2 == "waiting" && index($0, "pid " run) {print $3}'))
    for id in $ids; do [[ $put = *$id* ]] || { repo --language=en scheduler prioritize $id --priority=top | tail -1; put="$put $id"; }; done
    (( ${#ids} )) && (( waited += 10 )) && (( waited == 360 )) && print "[script] not admitted after 6 minutes: $ids"
    sleep 10
  done
  wait $run
}
bounded() { local limit=$1 log=$2; shift 2; admit 1200 $log env XLSX_JOURNEY_TIMEOUT_MS=$((limit * 1000)) perl -e 'alarm shift; exec @ARGV' $((limit + 15)) "$@"; grep "\[probe\]\|\] PASS\|\] FAIL\|RESULT\|^\[run\]\|capacity\]" $logs/$log.log | cut -c1-400; grep -q "\[probe\]\|\] PASS\|\] FAIL\|RESULT\|^\[run\]" $logs/$log.log || { print "no result from $log"; return 1; }; }
case $1 in
  prepare) python3 -I xlsx-run-sync.py && admit 2048 prepare zsh -c 'source ./pane-run.env.sh && NO_SERVE=1 zsh xlsx-pane-boot.sh'; tail -8 $logs/prepare.log | cut -c1-300 ;;
  serve) exec repo --language=en capacity run --memory=512 -- zsh pane-serve.sh ./pane-run.env.sh ;;
  run) bounded ${3:-900} run-$2 $bun xlsx-run-all.ts --phase=$2 ;;
  memory) for rows in ${@:2}; do bounded ${MEMORY_LIMIT:-300} memory-$rows $bun probe/probe-memory.ts $rows; done ;;
  filter) bounded 130 filter $bun probe/probe-filter.ts ;;
  chart) bounded 160 chart $bun xlsx-user-journeys.ts en --only=chart-edit ;;
  formats) for language in en de; do bounded 90 formats-$language $bun probe/probe-formats.ts $language; done ;;
  touch) for width in 375 768; do XLSX_TOUCH=$width bounded 160 touch-$width $bun probe/probe-touch.ts; done ;;
  chain) bounded 170 chain $bun xlsx-user-journeys.ts en --only=chain ;;
  speed) bounded 170 speed $bun probe/probe-speed.ts 100 1000 3000 ;;
  marks) bounded 170 marks $bun probe/probe-marks.ts 100 1000 ;;
  keys) bounded 130 keys $bun probe/probe-keys.ts ;;
  *) print "usage: $0 prepare|serve|run phase|memory rows...|filter|chart|formats|touch|chain|speed|marks|keys"; exit 2 ;;
esac
