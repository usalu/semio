#!/bin/zsh
OUT=$1; N=${2:-200}
for i in $(seq 1 $N); do
  P=$(ps -axo pid=,command= | /usr/bin/grep 'sidecar/.*ts cache$' | /usr/bin/grep -v grep | awk '{print $1}' | head -1)
  if [ -n "$P" ]; then
    E=$(ps -p $P -o etime= | tr -d ' '); R=$(ps -p $P -o rss= | tr -d ' ')
    F=$(/usr/bin/footprint -p $P 2>/dev/null | /usr/bin/grep -E 'Footprint:' | sed 's/.*Footprint: //;s/ (.*//')
    C=$(lsof -nP -p $P -a -iTCP 2>/dev/null | wc -l | tr -d ' ')
    echo "$(date +%T) pid=$P etime=$E rss_kb=$R footprint=$F tcp=$C"
  else echo "$(date +%T) none"; fi
  sleep 5
done
