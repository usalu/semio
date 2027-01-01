#!/bin/sh
# ▶️ Starts the one feeder of play's pieces, apart from any chat; refuses when one runs. Usage: sh start-feeder.sh <most untaken lines per choice of machines>
D="$(cd "$(dirname "$0")" && pwd)"; pgrep -f "[f]eed-pool.py $D/play-pieces.jsonl" >/dev/null && { echo "one runs already"; exit 3; }
echo "--- $(date +%T) began" >> "$D/🗑️generated/feed-pool.log"
exec python3 -I "$HOME/.local/share/semio/rce-watch/start-apart.py" "$D/🗑️generated/feed-pool.log" python3 -I "$D/feed-pool.py" "$D/play-pieces.jsonl" "$HOME/.local/share/semio/rce-logs/20261231" "--open=$1" --minutes=600
