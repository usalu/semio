#!/usr/bin/env bash
# usage: granted.sh <memory MB> <cpu> <command...> — use the local capacity gate, or wait for reclaimable memory when the fleet share is unavailable.
set -eu
export SEMIO_LANGUAGE=en
memory=$1
cores=$2
shift 2
if [ "${CAD_LOCAL_CAPACITY_FALLBACK:-0}" != 1 ]; then
  here="$(cd "$(dirname "$0")" && pwd)"
  scratch="$here/../🗑️generated"
  mkdir -p "$scratch"
  answer=$(mktemp "$scratch/capacity-XXXXXX")
  (stat /Volumes/semio-store >/dev/null 2>&1 && echo yes > "$answer") </dev/null >/dev/null 2>&1 &
  probe=$!
  trap 'kill "$probe" 2>/dev/null || true; rm -f "$answer"' EXIT
  for i in $(seq 1 8); do
    [ -s "$answer" ] && break
    kill -0 "$probe" 2>/dev/null || break
    sleep 1
  done
  if [ -s "$answer" ]; then
    repo capacity run --memory="$memory" --cpu="$cores" -- "$@" &
    child=$!
    bash "$here/../keep-run-prioritised.sh" "$child" >/dev/null 2>&1 &
    wait "$child"
    exit $?
  fi
  kill "$probe" 2>/dev/null || true
  rm -f "$answer"
  trap - EXIT
fi
free() {
  vm_stat | awk '/page size of/ {s=$8} /^Pages (free|inactive|speculative|purgeable):/ {gsub("\\.","",$NF); p+=$NF} END {printf "%d", p*s/1048576}'
}
echo "Native fallback requires $((memory+1500)) MB of reclaimable memory"
until [ "$(free)" -ge $((memory+1500)) ]; do sleep 5; done
exec "$@"
