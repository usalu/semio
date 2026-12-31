#!/bin/sh
# 🔁️ Runs one round of live's lock watcher, then rests a minute, detached and at the lowest priority, until the hub's sync starts it as a role (lock-watch-starts-with-the-server-stage). Each round is a process of its own that ends and guards itself against a second one. Ends when the file 🗑️generated/lock-watch-stop exists or when the role runs. Start once: nohup sh lock-watch-loop.sh > /dev/null 2>&1 &
D="$(cd "$(dirname "$0")" && pwd)"; cd "${D%/.🧬semio/*}" || exit 9; L="$D/🗑️generated/lock-watch-rounds.log"; X="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔒️lock-watch/🛰️sidecar/🟦️.ts"
[ -f "$X" ] || { echo "the watcher is not on live yet"; exit 9; }
while [ ! -f "$D/🗑️generated/lock-watch-stop" ]; do
  nice -n 19 "$HOME/.bun/bin/bun" "$X" round --root="$PWD" --state="$PWD/.cache/f/lock-watch" --store=/Users/Shared/semio-store >> "$L" 2>&1; r=$?
  [ $r = 3 ] && grep -q '"name": *"lock-watch"' "🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🔣️.json" && break
  [ $r = 0 ] || echo "$(date '+%d %T') round ended with $r" >> "$L"
  sleep 60
done
