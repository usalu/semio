#!/usr/bin/env bash
# Usage: queue.sh   the single runner of this folder: takes the lines of 🗑️generated/volume-cure/queue.txt (appended while it runs) one after the other, never two at a time, each under its own capacity request of MEMORY MB (default 1000): `build <plant>...` (crowns-all.sh), `proof <plant>...` (proof.sh), `validate <plant>` (validate.sh cand-run) `land <plant>...` (land.sh, no request), `run <script.ts> [args]` (many.sh), `catalog-proof <plant>...` and `catalog-validate <plant>` (proof.sh and validate.sh of the catalog file, label catalog-run) and `look <plant>...` (look.sh of the catalog file at the four scales, one request per plant); a line END stops it
set -uo pipefail
HERE="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; O="$(cd "$HERE/../.." && pwd)/🗑️generated/volume-cure"; touch "$O/queue.txt"; export MEMORY="${MEMORY:-1000}"
while :; do
  line="$(head -1 "$O/queue.txt")"
  if [ -z "$line" ]; then sleep 15; continue; fi
  tail -n +2 "$O/queue.txt" > "$O/queue.next" && mv "$O/queue.next" "$O/queue.txt"
  read -r -a words <<< "$line"
  echo "== $(date +%H:%M:%S) $line"
  case "${words[0]}" in
    END) exit 0 ;;
    build) "$HERE/crowns-all.sh" "${words[@]:1}" ;;
    proof) "$HERE/proof.sh" "${words[@]:1}" ;;
    validate) "$HERE/validate.sh" cand-run "${words[1]}" ;;
    land) "$HERE/land.sh" "${words[@]:1}" ;;
    run) "$HERE/many.sh" "${words[*]:1}" ;;
    catalog-proof) CATALOG=1 "$HERE/proof.sh" "${words[@]:1}" ;;
    catalog-validate) CATALOG=1 "$HERE/validate.sh" catalog-run "${words[1]}" ;;
    look) for plant in "${words[@]:1}"; do CATALOG=1 "$HERE/look.sh" catalog "$plant" 50 100 200 500; done ;;
    *) echo "unknown line: $line" ;;
  esac
done
