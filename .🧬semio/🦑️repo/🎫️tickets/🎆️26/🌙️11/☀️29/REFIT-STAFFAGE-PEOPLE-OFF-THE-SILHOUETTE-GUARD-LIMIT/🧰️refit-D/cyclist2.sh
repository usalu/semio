#!/bin/zsh
# 🚴️ The diagnosis of the cyclist's trial copy of `pedal.py` inside one grant, nothing written: residuals of all clips at 9, 17 and 33 times (`clips.sh`) and the five style renditions in both riding clips at 17 times (`styles.ts`).
source "${0:A:h}/env.sh"
zsh "$D/clips.sh" "9 17 33" "$GEN/try/cyclist.json"; grep -E "ABOVE" "$GEN/clips/cyclist-copy.txt" | head -12
zsh "$A/run.sh" "$D/styles.ts" "$GEN/try/cyclist.json" 17 pedal-cycle brake-and-stop 2>&1 | cut -c1-300 | tail -30
