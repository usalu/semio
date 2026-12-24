#!/bin/sh
# usage: standalone-build.sh LOG [repo ./📜️script.ts arguments...]   (default: components describe bim)
# Runs one command in the standalone checkout (FROZEN, default ~/.frz/w), again after capacity exits, at most 20 times.
log=${1:?absolute log path}
shift
[ $# -gt 0 ] || set -- components describe bim
cd "${FROZEN:-$HOME/.frz/w}" || exit 1
[ -f .metadata_never_index ] && [ "$(pwd -P)" != /Users/ueli/Documents/semio ] || exit 1
[ -x .standalone/bin/repo ] || { echo "no own launcher; run standalone.py" >&2; exit 1; }
export PATH="$PWD/.standalone/bin:$PATH"
export SEMIO_LANGUAGE=en SEMIO_OFFLOAD_FLEET_SLOTS=0 SEMIO_BUILD_MODE=prototype
attempt=0
while :; do
  attempt=$((attempt + 1))
  start=$(wc -l 2>/dev/null <"$log" || echo 0)
  echo "[standalone-build] attempt $attempt $(date '+%T') free $(df -g . | awk 'NR==2{print $4}') GiB: $*" >>"$log"
  repo ./📜️script.ts "$@" >>"$log" 2>&1
  code=$?
  echo "[standalone-build] attempt $attempt ended $code $(date '+%T')" >>"$log"
  [ $code -eq 0 ] && break
  case $code in
    75 | 143 | 137) ;;
    *) tail -n +"$((start + 1))" "$log" | grep -q ComponentGrowthUnattainableErrorV1 || break ;;
  esac
  [ $attempt -ge 20 ] && break
  [ "$(df -g . | awk 'NR==2{print $4}')" -ge 16 ] || { echo "[standalone-build] stopped: under 16 GiB free" >>"$log"; break; }
  sleep 60
done
exit $code
