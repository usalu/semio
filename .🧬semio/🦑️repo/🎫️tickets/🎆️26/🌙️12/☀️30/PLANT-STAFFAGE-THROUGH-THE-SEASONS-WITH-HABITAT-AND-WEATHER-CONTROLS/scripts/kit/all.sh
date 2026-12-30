#!/bin/bash
# 🧾️ The sheets and checks of the two pilots through the render server, one request after the other. Log: T/🗑️generated/kit/all.log.
R=/Users/ueli/Documents/semio; T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️30/PLANT-STAFFAGE-THROUGH-THE-SEASONS-WITH-HABITAT-AND-WEATHER-CONTROLS"; K="$T/scripts/kit"; G="$T/🗑️generated/kit"
one() { "$K/sheet.sh" "$@"; }
one common-ash - 50 elevation dormant,flowering,leaf-out,fruit-ripe a50e1 --width 3200
one japanese-cherry - 50 axonometric dormant,flowering c50x --width 2400
one common-ash - 50 axonometric dormant,full-leaf a50x --width 2400
for s in 100 200 500; do one common-ash - $s elevation dormant,flowering,fruit-ripe a${s}e --width 2400; one japanese-cherry - $s elevation dormant,flowering,full-leaf c${s}e --width 2400; done
cd "$R"; for a in common-ash japanese-cherry; do "$T/render.sh" check --asset $a --static --attach > "$G/check-$a.log" 2>&1; echo "check $a $?"; done
one japanese-cherry - 50 elevation bud-swell,petal-fall,autumn-colour,leaf-fall c50e2 --width 3200
one common-ash - 50 elevation bud-swell,leaf-colour,leaf-fall a50e2 --width 2700
one common-ash - 50 plan dormant,leaf-fall a50p --width 2400
one japanese-cherry - 50 plan dormant,petal-fall c50p --width 2400
one common-ash - 50 front dormant,leaf-out a50f --width 2000
one japanese-cherry - 50 front dormant,flowering c50f --width 2000
one common-ash - 50 elevation dormant,full-leaf a50snow --snow 1 --width 2000
one japanese-cherry - 100 elevation dormant,flowering c-aquarell --style aquarell --width 1600
one common-ash - 100 elevation dormant,full-leaf a-manga --style manga --width 1600
one japanese-cherry - 100 elevation dormant,flowering c-goofy --style goofy --width 1600
one common-ash - 100 elevation dormant,full-leaf a-futuristic --style futuristic --width 1600
one japanese-cherry - 100 elevation dormant,flowering c-retro --style retro --width 1600
echo done
