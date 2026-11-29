#!/usr/bin/env bash
# Usage: chain.sh <script under 🎓️teaching> <scene> <seconds> <variant...>: runs the named variants (base-ql15, live-preview, live-final) one after the other; before = snapshot ff42158b9733 at -ql 480p15, after = live tree at 854x480@15 per profile; same scene time window.
set -u
T="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ROOT="$(cd "$T/../../../../../../.." && pwd)"
cd "$ROOT" || exit 2
script=$1 scene=$2 seconds=$3
shift 3
for name in "$@"; do
  case $name in base-ql15) use=${SCRIPT_BASE:-$script};; *) use=${SCRIPT_LIVE:-$script};; esac
  case $name in
    base-ql15) args=(base base-ql15 --quality l --fps 15) ;;
    live-preview) args=(live live-preview --profile preview --resolution 854,480 --fps 15) ;;
    live-final) args=(live live-final --profile final --resolution 854,480 --fps 15) ;;
  esac
  echo "[DEBUG] load-before $name $(uptime | sed 's/.*load/load/')"
  repo capacity run --memory=2500 -- bash "$T/bench/run-mac-bench.sh" "${args[0]}" "${args[1]}" "$use" "$scene" "${args[@]:2}" --stop-after-seconds "$seconds" 2>&1 | grep -av "capacity\] waiting"
  echo "[DEBUG] load-after $name $(uptime | sed 's/.*load/load/')"
done
