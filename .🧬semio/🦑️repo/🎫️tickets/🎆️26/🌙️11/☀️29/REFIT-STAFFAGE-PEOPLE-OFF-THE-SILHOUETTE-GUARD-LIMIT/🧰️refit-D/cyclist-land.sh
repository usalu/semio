#!/bin/zsh
# 🛬️ The cyclist's write and proof inside one grant: gate and measure of the trial copy of `brake.py` (`try-file.sh`), the write (`land.sh`, refused unless guard, gate, shares and check CLI of the copy are clean and the catalog file still is its base), the table of the takeover and the full proof on the new digest (`table.sh`, `prove.sh`), and the residuals of the three clips of the written file.
source "${0:A:h}/env.sh"
echo "#### try-file.sh"; zsh "$D/try-file.sh" cyclist
echo "#### land.sh"; zsh "$D/land.sh" cyclist || exit 1
echo "#### table.sh"; zsh "$D/table.sh" cyclist
echo "#### residual.ts"; for c in pedal-cycle brake-and-stop dismount; do zsh "$A/run.sh" "$D/residual.ts" cyclist $c 9 2>&1 | tail -1; done
echo "#### prove.sh"; zsh "$D/prove.sh" cyclist
