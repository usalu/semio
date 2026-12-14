#!/bin/zsh
# 7️⃣ One grant: every keyer once more, then the checks of every trial copy (`trial.sh`).
source "${0:A:h}/env.sh"
zsh "$G/round5.sh" parent-with-stroller walking-commuter office-worker-carrying-laptop person-carrying-shopping-bags person-in-rain-poncho person-in-winter-coat person-with-arm-sling postal-carrier nurse-walking | grep -v "^  \(heel\|ball\|contact\|shank\|thigh\|foot\|toe\)-" | cut -c1-330
python3 "$G/pregnant-normals.py" "$(ls "$C"/*/pregnant-person/🔣️.json)" "$GEN/try/pregnant-person.json" && shasum -a 256 < "$(ls "$C"/*/pregnant-person/🔣️.json)" | cut -c1-16 > "$GEN/try/pregnant-person.base"
rm -f "$GEN/trial.txt"
zsh "$G/trial.sh" "$@"
