#!/bin/zsh
# 🛫️ Flies repo-mcp:install and flies again only while the failure is the compiler admission wait (finished units are kept). A landing promotes the published native binaries (the promote verb of the SOURCE entry of this checkout, run by node with --worktree, never the installed boot program, so the first flight that carries the verb can use it; --flight <id> is the 2nd argument, default the name of the status file); a promotion that fails ends with exit 76 so the landing counts as failed and no worker adopts the new binary silently.
setopt NO_BG_NICE
cd /Users/ueli/Documents/semio || exit 2
out="$1"; export SEMIO_LANGUAGE=en
for round in 1 2 3 4 5 6; do
  log="$out-r$round.txt"
  echo "START round=$round $(date +%H:%M:%S)" >> "$out.status"
  repo run repo-mcp:install > "$log" 2>&1; rc=$?
  echo "END round=$round rc=$rc $(date +%H:%M:%S)" >> "$out.status"
  if [ $rc -eq 0 ]; then
    flight="${2:-$(basename "$out")}"; root=/Users/ueli/Documents/semio
    node "$root/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica/🥾️entry/🟨️.mjs" promote --flight "$flight" --worktree "$root" > "$out-promote.txt" 2>&1; prc=$?
    echo "PROMOTE flight=$flight rc=$prc $(date +%H:%M:%S)" >> "$out.status"
    [ $prc -eq 0 ] && exit 0
    exit 76
  fi
  /usr/bin/grep -q 'admission-tempfail' "$log" || exit $rc
  /usr/bin/grep -qE '^error\[' "$log" && exit $rc
  sleep 10
done
exit 75
