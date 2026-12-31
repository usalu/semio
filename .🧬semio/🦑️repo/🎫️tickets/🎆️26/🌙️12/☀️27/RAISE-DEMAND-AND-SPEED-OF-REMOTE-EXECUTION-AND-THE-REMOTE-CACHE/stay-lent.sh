#!/bin/sh
# 🔁️ Keeps one marked worker lent whenever its limits allow it: proves the priority if no proof counts, lends, waits until the lend is over, rests three minutes, begins again. All limits are those of open-next.py and of the two watchers. One run per machine. Usage, from the checkout root on the hub: python3 -I start-apart.py <err> sh stay-lent.sh <worker> <hours>
exec >&2; W=$1; H="$HOME/.local/share/semio/rce-watch"; R="$HOME/.local/share/semio/rce-logs/20261231"; E=$(( $(date +%s) + $2 * 3600 )); K="$R/stay-lent-$W.pid"
[ -f "$K" ] && kill -0 "$(cat "$K")" 2>/dev/null && { echo "$W: one runs already"; exit 3; }
echo $$ > "$K"
export RCE_LOGS="$R"
while [ "$(date +%s)" -lt $E ]; do
 while pgrep -f "lend-for-units.py $W " > /dev/null; do sleep 15; done
 sh "$H/prove-then-lend.sh" "$W" 30; C=$?
 [ $C -eq 1 ] && { echo "$(date +%T) $W stopped: its proof was not green"; break; }
 [ $C -eq 0 ] || continue
 while pgrep -f "lend-for-units.py $W " > /dev/null; do sleep 15; done
 tail -n 40 "$R/open-${W#g1-}.log" | grep CLOSING | tail -n 1 | grep -qE "started anew|sends changes" && { echo "$(date +%T) $W ATTENTION, stays shut: $(grep CLOSING "$R/open-${W#g1-}.log" | tail -n 1)"; break; }
 echo "$(date +%T) $W the lend is over: $(grep CLOSING "$R/open-${W#g1-}.log" | tail -n 1 | cut -c1-160)"; sleep 180
done; rm -f "$K"
