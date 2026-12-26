#!/bin/sh
# 👀️ One line per finished check, gateway or live test; also when the check runner stops with work left, or the disk gets low.
cd "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️22/COMPLETE-SEMIO-MCP-CONTROL-OF-EVERY-ARTIFACT-EDITOR/🗑️generated" || exit 1
a=$(wc -l < editors/night-checks.txt); b=$(wc -l < editors/wave-status.txt); c=$(wc -l < G/live-night.txt); low=0; gone=0
while :; do
  sleep 20
  n=$(wc -l < editors/night-checks.txt); [ "$n" -gt "$a" ] && tail -n +$((a+1)) editors/night-checks.txt | grep -v 'waits for its turn' | cut -c1-400; a=$n
  n=$(wc -l < editors/wave-status.txt); [ "$n" -gt "$b" ] && tail -n +$((b+1)) editors/wave-status.txt | cut -c1-300; b=$n
  n=$(wc -l < G/live-night.txt); [ "$n" -gt "$c" ] && tail -n +$((c+1)) G/live-night.txt | cut -c1-300; c=$n
  if ! pgrep -f '[n]ight-checks.py' > /dev/null && ls editors/check-later/*.json > /dev/null 2>&1; then [ $gone = 0 ] && echo "CHECK RUNNER STOPPED WITH CHECKS LEFT"; gone=1; else gone=0; fi
  g=$(df -g . | awk 'NR==2 {print $4}'); if [ "$g" -lt 14 ]; then [ $low = 0 ] && echo "LOW DISK: $g GiB"; low=1; else low=0; fi
done
