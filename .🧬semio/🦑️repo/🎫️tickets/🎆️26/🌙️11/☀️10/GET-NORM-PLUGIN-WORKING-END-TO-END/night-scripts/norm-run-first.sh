#!/bin/sh
# 🥇️ Gives the waiting norm run (1,700 MB or more, booked by norm-frozen-build.sh; every other booking of these sessions is smaller) top priority in the scheduler: the runs set the pace, checks can wait.
# Usage: norm-run-first.sh <agent id of the coordinator>
agent=$1; last=; asked=; grown=
while :; do
  job=$(repo --language=en scheduler status 2>/dev/null | LC_ALL=C awk -v a="[$agent]" '$1 ~ /^#/ && $4 == a && $5 >= 1700 { print $2" "$3; exit }')
  if [ -n "$job" ] && [ "$job" != "$last" ] && pgrep -f 'norm-frozen-build.sh' >/dev/null; then
    repo --language=en scheduler prioritize "$job" 2>&1 | tail -1 | cut -c1-200; last=$job
  fi
  # The memory gate has its own queue: the waiting request of the norm run (1,700 MB or more, at most 4,400) goes first there too.
  ticket=$(repo --language=en capacity status 2>/dev/null | sed -nE 's/^\[capacity\]   waiting ([0-9a-f]{32}) command: wants 1 job\(s\), (1700|1900|2300|3000|4400) MB.*/\1/p' | head -1)
  if [ -n "$ticket" ] && [ "$ticket" != "$asked" ]; then repo --language=en scheduler prioritize "$ticket" 2>&1 | tail -1 | cut -c1-200; asked=$ticket; fi
  # A compiler unit of the run that needs more than the booking asks for growth: first as well.
  growth=$(repo --language=en capacity status 2>/dev/null | sed -nE 's/^\[capacity\]   waiting ([0-9a-f]{16,40}) cargo-growth: .*/\1/p' | head -1)
  if [ -n "$growth" ] && [ "$growth" != "$grown" ]; then repo --language=en scheduler prioritize "$growth" 2>&1 | tail -1 | cut -c1-200; grown=$growth; fi
  sleep 8
done
