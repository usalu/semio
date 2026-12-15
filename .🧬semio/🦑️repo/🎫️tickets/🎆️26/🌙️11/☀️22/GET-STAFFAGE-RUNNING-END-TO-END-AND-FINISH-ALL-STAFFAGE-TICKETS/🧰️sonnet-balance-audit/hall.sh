#!/bin/zsh
cd /Users/ueli/Documents/semio
G="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🗑️generated/sonnet-balance-audit"
for pair in cafe-chair:tip-back stepladder:fold-up charcoal-grill:tilt-on-wheels used-park-armchair:drag-and-recline used-beer-garden-set:unfold used-beer-garden-set:maintenance used-viola:carry used-electric-bass-and-cabinet:groove used-electric-bass-and-cabinet:carry vacuum-cleaner:run-and-park; do
  a=${pair%%:*}; c=${pair##*:}
  f=$(ls 🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/*/$a/🔣️.json)
  repo tools exec bun -- "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-balance-audit/holds.ts" "/Users/ueli/Documents/semio/$f" $c --steps 40 > "$G/$a.$c.txt" 2>&1
done
for v in head live; do ASSET_DIR=$G/$v repo tools exec bun -- "/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️22/GET-STAFFAGE-RUNNING-END-TO-END-AND-FINISH-ALL-STAFFAGE-TICKETS/🧰️sonnet-balance-audit/silh.ts" --poses dairy-cow horse goat pig sheep roe-deer labrador-dog domestic-cat hedgehog used-dry-rotor-inline-pump used-trench-convector cafe-chair charcoal-grill vacuum-cleaner used-park-armchair used-concert-harp used-beer-garden-set used-viola used-electric-bass-and-cabinet stepladder used-drum-kit red-squirrel pigeon  > "$G/silh-$v.txt" 2>&1; done
echo done > "$G/hall.done"
