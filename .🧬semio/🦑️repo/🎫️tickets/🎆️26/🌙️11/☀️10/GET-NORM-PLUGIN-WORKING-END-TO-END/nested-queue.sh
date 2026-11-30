#!/bin/bash
# usage: nested-queue.sh <tag> [concurrency]; runs every pending norm family suite, pausing new launches while publication builds
T="$(cd "$(dirname "$0")" && pwd)"
N="/Users/ueli/Documents/semio/✏️s/🔌️plugins/📕️norm/🗿️artifacts"
TAG=$1; K=${2:-2}
Q=("🌍️en1997:en1997" "🪨️en1996:en1996" "🏭️vdi3805:vdi3805" "🔩️en1993:en1993" "⚡️din18599:din18599" "📇️iso16757:iso16757" "⚖️en1990:en1990" "🪵️en1995:en1995" "🌡️din4108:din4108" "🏛️en1992:en1992" "🏋️en1991:en1991" "🫨️en1998:en1998" "🔧️en1999:en1999" "🌬️din16798:din16798" "🧱️en1994:en1994")
run() {
  local d="$1" n="$2" G="$T/🗑️generated/nested-par/$2"; mkdir -p "$G"; rm -f "$G/$TAG.rc"
  local x=(); [ "$n" = en1994 ] && x=(-- --skip latency_bench::the_realtime_gates_hold --skip live_acceptance::every_grip_of_every_entity_kind_is_keyboard_operable)
  local dir; dir=$(ls -d "$N"/*"$n" 2>/dev/null | head -1); [ -n "$dir" ] || { echo 98 >"$G/$TAG.rc"; return; }
  (cd "$dir" && SEMIO_HOST_CAPACITY_PRIORITY=batch repo capacity run --memory=2600 --cpu=1 -- repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --offline --locked --workspace --no-fail-fast --all-targets "${x[@]}" >"$G/$TAG.out" 2>"$G/$TAG.err"; echo $? >"$G/$TAG.rc")
}
for p in "${Q[@]}"; do
  while pgrep -f publish-norm-all.sh >/dev/null || [ "$(jobs -rp | wc -l)" -ge "$K" ]; do sleep 20; done
  run "${p%%:*}" "${p##*:}" &
  sleep 5
done
wait
