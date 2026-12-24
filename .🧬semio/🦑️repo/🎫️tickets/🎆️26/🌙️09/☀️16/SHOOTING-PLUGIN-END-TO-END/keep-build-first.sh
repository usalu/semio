#!/bin/sh
# 🥇️ Orders the memory queue: small top-ups of compiles that already run come first, because they free their memory soonest, then the waiting request of one command. Ends after the time or when no such command is left. Usage: keep-build-first.sh <text in its command line> [minutes]
end=$(( $(date +%s) + ${2:-40} * 60 ))
while [ "$(date +%s)" -lt "$end" ]; do
  status=$(repo --language=en capacity status 2>/dev/null)
  growth=$(printf '%s\n' "$status" | sed -n 's/^\[capacity\]   waiting \([^ ]*\) cargo-growth: wants.*/\1/p' | head -1)
  if [ -n "$growth" ]; then
    repo --language=en scheduler prioritize "$growth" >/dev/null 2>&1
  else
    printf '%s\n' "$status" | sed -n 's/^\[capacity\]   waiting \([^ ]*\) command: wants.*pid \([0-9]*\).*/\1 \2/p' | while read -r key pid; do
      ps -o command= -p "$(ps -o ppid= -p "$pid" | tr -d ' ')" 2>/dev/null | grep -qF "$1" && repo --language=en scheduler prioritize "$key" >/dev/null 2>&1
    done
  fi
  sleep 12
done
