#!/bin/sh
# 🚦️ Runs one tool process inside one of four slots of this ticket and repeats it when the host warden ends it; full proofs (`--volumes`) run one after another; a stop signal ends it for good: sh run.sh <command>…
D="$(cd "$(dirname "$0")" && pwd)/🗑️generated/slots"; mkdir -p "$D"; N=0; S=; J=
SLOTS="1 2 3 4"; case " $* " in *" --volumes "*) SLOTS=proof;; esac
take() { for i in $SLOTS; do if mkdir "$D/$i" 2>/dev/null; then echo $$ > "$D/$i/pid"; S="$D/$i"; return 0; fi; p=$(cat "$D/$i/pid" 2>/dev/null); if [ -n "$p" ] && ! kill -0 "$p" 2>/dev/null; then rm -rf "$D/$i"; fi; done; return 1; }
free() { if [ -n "$S" ]; then rm -rf "$S"; S=; fi; }
stop() { trap - INT TERM; if [ -n "$J" ]; then kill "$J" 2>/dev/null; wait "$J" 2>/dev/null; fi; free; exit "$1"; }
trap 'free' EXIT; trap 'stop 130' INT; trap 'stop 143' TERM
exec 3<&0
while :; do
  until take; do sleep 1; done
  "$@" <&3 & J=$!; wait "$J"; C=$?; J=
  free
  case $C in 137|143) N=$((N+1)); [ $N -ge 20 ] && exit $C; echo "ended by the host ($C), attempt $N" >&2; sleep $((N*3));; *) exit $C;; esac
done
