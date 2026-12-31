#!/bin/sh
# 🧊 typecheck-in-finished-pool.sh <stage folder>: `repo stage typecheck`, but only while a finished pool copy is free, so that no whole folder is cloned on the hub (main session, 30 December, 22:4x). Finished: the marker lies in it, no `.real` folder beside it. Free: nobody holds its lock. Otherwise exit 6 and nothing runs. Start through hub-slot.py.
P="$HOME/.l/3f08"; good=
for i in 0 1 2 3; do [ -f "$P/pool-$i/.land-overlay" ] && [ ! -e "$P/pool-$i.real" ] && [ -z "$(lsof -t "$P/pool-$i.lock" 2>/dev/null)" ] && good="$good pool-$i"; done
[ -n "$good" ] || { echo "[pool] no finished pool copy is free, nothing ran"; exit 6; }
echo "[pool] finished and free:$good"; cd "$HOME/Documents/semio" || exit 9
exec timeout --signal=INT 2640 repo stage typecheck "$1" --language=en
