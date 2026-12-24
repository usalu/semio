#!/bin/sh
# 🔐️ Keeps the Forms and question-provider locks current while a build waits in the memory queue: refreshes a lock offline when a workspace or framework manifest is newer than it. Ends when no rust-run.sh is left. lock-keeper.sh
here=$(cd "$(dirname "$0")" && pwd); root=$(cd "$here/../../../../../../.." && pwd); cd "$root" || exit 2
log="$here/🗑️generated/rust/lock-keeper.log"; : > "$log"
export SEMIO_REMOTE_CACHE_UPLOAD=false
while pgrep -f 'rust-run\.sh' > /dev/null; do
  for workspace in '✏️s/🔌️plugins/📋️forms/🗿️artifacts/📋️forms' '✏️s/🔌️plugins/📖️playbook/🧩️extensions/🌀️procedural'; do
    stamp="$here/🗑️generated/rust/.kept-$(printf %s "$workspace" | cksum | cut -d' ' -f1)"
    [ -f "$stamp" ] || touch -r "$workspace/Cargo.lock" "$stamp"
    if [ -n "$(find 🧰️framework "$workspace" ✏️s/🔌️plugins/📖️playbook ✏️s/🔌️plugins/🗄️stdio -name Cargo.toml -newer "$stamp" -not -path '*/target/*' -not -path '*/node_modules/*' -print -quit 2>/dev/null)" ]; then
      touch "$stamp.next"
      repo cargo --store=shared --configuration=prototype --language=en -- update --workspace --offline --manifest-path "$workspace/Cargo.toml" > "$log.part" 2>&1; code=$?
      echo "$(date '+%H:%M:%S') exit $code $(grep -cE '^ *(Adding|Removing|Updating)' "$log.part") changes $workspace" >> "$log"
      [ $code -eq 0 ] && mv "$stamp.next" "$stamp" || { grep -E '^error' "$log.part" | head -2 >> "$log"; rm -f "$stamp.next"; }
    fi
  done
  sleep 30
done
echo "$(date '+%H:%M:%S') no build left" >> "$log"
