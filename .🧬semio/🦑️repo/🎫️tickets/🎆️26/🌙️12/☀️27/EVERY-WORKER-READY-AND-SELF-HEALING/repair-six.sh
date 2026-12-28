#!/usr/bin/env bash
# Asks once more for the damaged names and folders of six backups, now that replies arrive undamaged (mesh-reply-decoding, live since 28 December 00:56). The running listing of g1-m17 (own process) rests meanwhile, stopped between two calls. Reading only, one mesh call at a time.
set -u
T="$(cd "$(dirname "$0")" && pwd)"; S="$HOME/.local/share/semio"; C=('.🧬semio/🦑️repo/⚡️cache' '.🧬semio/🎓️teaching/⚡️cache')
export FLOOR_GIB=30 ORDER=0 REPAIR=1 SEMIO_REPO_SELF_REINSTALL=off
P=$(pgrep -f 'python3?.*worker-unpublished-compare[.]py g1-m17' | while read -r p; do ps -o comm= -p "$p" | grep -qi python && echo "$p"; done | tail -1)
back(){ [ -n "$P" ] && kill -CONT "$P" 2>/dev/null; echo "$(date +%T) g1-m17 goes on"; }; trap back EXIT
if [ -n "$P" ]; then for _ in $(seq 600); do [ -z "$(pgrep -P "$P")" ] && { kill -STOP "$P"; [ -z "$(pgrep -P "$P")" ] && break; kill -CONT "$P"; }; sleep 0.3; done; echo "$(date +%T) g1-m17 rests, pid $P $(ps -o stat= -p "$P")"; fi
for o in g1-m11 g1-m02 g1-m01 g1-m06 g1-m22 g1-m18; do d="$S/${o#g1-}-unpublished-rest-2026-12-27"; echo "$(date +%T) $o starts"
 for try in 1 2; do nice -n 15 python3 -I "$T/worker-unpublished-compare.py" "$o" "" "$d" "${C[@]}" >> "$d/whole.log" 2>&1 && break; sleep 30; done
 echo "$(date +%T) $o repair exit $? | $(tail -4 "$d/whole.log" | tr '\n' ' ' | cut -c1-500)"; done
