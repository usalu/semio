#!/bin/sh
# usage: release-component-build.sh SNAPSHOT_ROOT [LOG]
# Describes bim in release mode from a sealed snapshot, again after capacity exits, at most 20 times, and copies the finished component to ~/.frz/bim-component-release.
# See component-optimised-1223.md before starting: this recompiles every unit and gives only a small speed gain.
root=${1:?snapshot root}
T=$(cd "$(dirname "$0")" && pwd)
log=${2:-$T/🗑️generated/release-component.log}
cd "${T%/.🧬semio/*}" || exit 1
mkdir -p "$(dirname "$log")"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=release
marker=$(mktemp) || exit 1
attempt=0
while :; do
  [ "$(df -g . | awk 'NR==2{print $4}')" -ge 16 ] || { echo "[release-build] stopped: under 16 GiB free" | tee -a "$log"; exit 1; }
  attempt=$((attempt + 1))
  start=$(wc -l 2>/dev/null <"$log" || echo 0)
  echo "[release-build] attempt $attempt $(date '+%T') root $root" | tee -a "$log"
  repo ./📜️script.ts components describe bim --profile release --snapshot-root "$root" >>"$log" 2>&1
  code=$?
  echo "[release-build] attempt $attempt ended $code $(date '+%T')" | tee -a "$log"
  [ $code -eq 0 ] && break
  case $code in
    75 | 143 | 137) ;;
    *) tail -n +"$((start + 1))" "$log" | grep -qE 'ComponentGrowthUnattainableErrorV1|ResourceLoanDeadlineExhausted:' || exit $code ;;
  esac
  [ $attempt -ge 20 ] && exit $code
  sleep 60
done
wasm=$(find "$root/🌎️hub/🧩️compositions/🏙️bim" "$PWD/🌎️hub/🧩️compositions/🏙️bim" -path '*dist/components/release/semio_hub_bim_component.wasm' -newer "$marker" 2>/dev/null | head -1)
[ -n "$wasm" ] || { echo "[release-build] built, but no new release component found; see the report path in $log" | tee -a "$log"; exit 1; }
mkdir -p "$HOME/.frz/bim-component-release" && cp "$wasm" "$HOME/.frz/bim-component-release/" && ls -l "$HOME/.frz/bim-component-release" | tee -a "$log"
