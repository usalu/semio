#!/bin/zsh
# 🚲️ The cyclist's round inside one grant: the residuals of the three clips of the catalog file and of the trial copy of `brake.py` at 9, 17 and 33 times (`residual.ts`), then gate and measure of the copy (`try-file.sh`), the write (`land.sh`) and the full proof (`prove.sh`).
source "${0:A:h}/env.sh"
f="$C/👤️humans/cyclist/🔣️.json"; t="$GEN/try/cyclist.json"
for x in "$f" "$t"; do echo "#### residuals of ${x:t} $(shasum -a 256 < "$x" | cut -c1-16)"; for n in 9 17 33; do for c in pedal-cycle brake-and-stop dismount; do zsh "$A/run.sh" "$D/residual.ts" "$x" $c $n 2>&1 | grep -E "ABOVE|times above|rror" | cut -c1-330; done; done; done
zsh "$A/run.sh" "$D/residual.ts" "$t" brake-and-stop 33 2>&1 | cut -c1-260
[[ "$1" == land ]] || exit 0
echo "#### try-file.sh"; zsh "$D/try-file.sh" cyclist
echo "#### land.sh"; zsh "$D/land.sh" cyclist || exit 1
echo "#### prove.sh"; zsh "$D/prove.sh" cyclist
