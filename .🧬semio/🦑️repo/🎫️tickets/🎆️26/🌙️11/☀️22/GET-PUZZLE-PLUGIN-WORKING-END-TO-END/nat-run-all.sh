#!/usr/bin/env bash
T="/home/deck/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-PUZZLE-PLUGIN-WORKING-END-TO-END"; P="/home/deck/semio/✏️s/🔌️plugins/🧩️puzzle"
for w in "◻️2d:🗿️artifacts/◻️2d" "🧊️3d:🗿️artifacts/🧊️3d" "🖐️5d:🗿️artifacts/🖐️5d" "plugin:."; do
  n=${w%%:*}; d=${w#*:}
  NAT_JOBS=1 "$T/nat-native-tests.sh" "$T/🗑️generated/nat-$(echo $n | tr -cd 'a-z0-9').log" 6500 --manifest-path "$P/$d/Cargo.toml" --workspace --no-fail-fast
done
echo ALLDONE >> "$T/🗑️generated/nat-done.log"
