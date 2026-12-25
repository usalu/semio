#!/bin/zsh
# 🧹️ Frees memory that waiting builds need: stops the graph service once no task uses it (it reserves 1.5 GB for good and starts again on demand).
# The replica daemon is never restarted from here: each restart interrupted its tree walk and pack check (blocker g1-m20-749).
# Usage: memory-caretaker.sh
cd /Users/ueli/Documents/semio; export SEMIO_LANGUAGE=en LC_ALL=en_US.UTF-8; idle=0
while :; do
  if repo capacity status 2>/dev/null | grep -q 'running .* interactive-service'; then
    if ps -axwwo command= | grep -av grep | grep -qaE '/repo (run|run-many|affected|exec|test) '; then idle=0; else idle=$((idle+1)); fi
    [ $idle -ge 2 ] && { repo service host stop >/dev/null 2>&1; echo "$(date +%T) graph service stopped"; idle=0; }
  fi
  sleep 120
done
