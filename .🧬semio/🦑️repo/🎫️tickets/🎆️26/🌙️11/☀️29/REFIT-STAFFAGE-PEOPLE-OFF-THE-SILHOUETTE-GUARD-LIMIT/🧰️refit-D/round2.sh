#!/bin/zsh
# 🔁️ The second round inside one grant: the cyclist's write and proof (`cyclist-land.sh`), its clips at 9, 17 and 33 times and its style renditions on the written file, then the clips of the 33 other people at 17 and 33 times (`clips.sh`).
source "${0:A:h}/env.sh"
zsh "$D/cyclist-land.sh" || exit 1
echo "#### clips of the written cyclist"; zsh "$D/clips.sh" "9 17 33" cyclist
echo "#### styles"; zsh "$A/run.sh" "$D/styles.ts" cyclist 17 pedal-cycle brake-and-stop 2>&1 | cut -c1-300 | tail -12
echo "#### clips of the others"; zsh "$D/clips.sh" "17 33" $(grep -v '^cyclist$' "$D/people.txt")
