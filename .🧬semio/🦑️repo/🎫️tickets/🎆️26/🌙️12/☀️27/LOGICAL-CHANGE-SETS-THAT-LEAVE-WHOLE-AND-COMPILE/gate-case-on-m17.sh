#!/bin/zsh
# usage: gate-case-on-m17.sh good|broken [<not before HHMM>] ; one gate case on g1-m17 with a one-job pass; reports with exit 9 when the job has not started there within 120 s (the client goes on; it is ended by hand). Writes only below 🗑️generated.
C="${0:A:h}"; R="${C%/.🧬semio/*}"; N=$1; G="$C/🗑️generated/gate-$N.out"; REPO=~/.local/share/semio/repo/g/f13dd8e56ed6eba9e05594ab897762c9965f540b17ab90b03841f32c0117909f/repo; cd "$R"
free() { python3 -I -c "import json;print(int(json.load(open('/Users/Shared/semio-store/v1/origins/g1-m17/host.json'))['disk']['freeBytes']/2**30*10)/10)" }
state() { SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en "$REPO" remote-execution status 2>/dev/null | python3 -I -c "
import json,sys
t=sys.stdin.read();d=json.loads(t[t.index('{'):]);s=(d.get('data') or d)['server'];w=[x for x in s['workers'] if x.get('origin')=='g1-m17'];q=sum(p['queued'] for p in s['platforms'] if 'semio-operation=cargo' in p['key'])
print('m17 running',sum(x['running'] for x in w),'refused',sum(x['refused'] for x in w),'cargo jobs queued',q)" }
while [ "$(date +%H%M)" -lt ${2:-0} ]; do sleep 5; done; n=0; while [[ "$(state)" != "m17 running 0"* ]]; do n=$((n+1)); [ $n -gt 40 ] && { echo "$(date +%T) not started: g1-m17 busy for ten minutes"; exit 2; }; sleep 15; done
f=$(free); echo "$(date +%T) $N: g1-m17 free $f GiB | $(state)"; [ "${f%.*}" -ge 29 ] || { echo "not started: under 29 GiB"; exit 2; }
s=$(date +%s); SEMIO_TRIAL_AVOID=g1-m21,g1-m18,g1-m10,g1-m07,g1-m03,g1-m19,g1-m06,g1-m22 python3 -I ~/.local/share/semio/rce-watch/with-pass.py g1-m17 10 "change-sets trial, $N case" -- sh "$C/switch-day-cases.sh" --case=$N --stage=gate-mended-joint-CHECK-ONLY-stage > "$G" 2>&1 & P=$!
ran=0; while kill -0 $P 2>/dev/null; do
 sleep 12; t=$(( $(date +%s)-s )); z=$(state); echo "$(date +%T) after $t s: $z"
 case "$z" in "m17 running 0"*) ;; *) ran=1;; esac
 if [ $ran = 0 ] && [ $t -gt 120 ] && [[ "$z" != *"queued 0" ]]; then
  echo "NOT STARTED within 120 s; end my own client by hand:"; pgrep -P $P | while read -r k; do ps -o pid,ppid,lstart,command -p $k | tail -1 | cut -c1-150; done; ps -o pid,ppid,lstart,command -p $P | tail -1 | cut -c1-150; exit 9
 fi
done; wait $P; echo "exit $? after $(( $(date +%s)-s )) s, free now $(free) GiB"; tail -12 "$G" | cut -c1-400
