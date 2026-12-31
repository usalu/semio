#!/bin/sh
# 🧲️ First the hub's lock, then the plugin and dev locks the watcher holds as misfits, each with follow-and-land.py for up to 40 minutes. Usage, from the checkout root: sh follow-two.sh
D="$(dirname "$0")"; python3 -I "$D/follow-and-land.py" hub-lock-follows-live-stage 40 "🌎️hub"; echo "hub: exit $?"
python3 -I -c 'import json;print("\n".join(w for w in json.load(open(".cache/f/lock-watch/state.json"))["workspaces"] if w!="🌎️hub"))' > "$D/🗑️generated/misfits-now.txt"
set --; while IFS= read -r w; do set -- "$@" "$w"; done < "$D/🗑️generated/misfits-now.txt"
[ $# -gt 0 ] && { python3 -I "$D/follow-and-land.py" plugin-locks-follow-live-stage 40 "$@"; echo "others: exit $?"; }
