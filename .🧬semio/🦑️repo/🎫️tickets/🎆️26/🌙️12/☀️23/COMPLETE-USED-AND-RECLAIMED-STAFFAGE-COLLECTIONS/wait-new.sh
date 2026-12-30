#!/bin/bash
# ⏳️ Waits until the number of published renditions or complete assets changes, at most ~9 minutes: wait-new.sh
cd "$(dirname "$0")"; a="$(python3 status.py --open)"; for i in $(seq 1 ${1:-17}); do sleep 30; b="$(python3 status.py --open)"; [ "$a" != "$b" ] && [ $i -gt 3 ] && break; done
diff <(echo "$a") <(echo "$b") | grep '^>' | cut -c1-200; uptime | sed 's/.*load/load/'; memory_pressure | tail -1; date +%H:%M
