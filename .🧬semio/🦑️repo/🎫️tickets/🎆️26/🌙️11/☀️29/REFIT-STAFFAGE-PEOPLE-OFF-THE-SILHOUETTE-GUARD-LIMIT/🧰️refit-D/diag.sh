#!/bin/zsh
# 🔬️ The diagnosis round inside one grant, nothing written to the catalog: the residuals of the cyclist (`cyclist.sh` without `land`) and whether the ops of this folder are on disk (`applied.sh`).
source "${0:A:h}/env.sh"
zsh "$D/cyclist.sh"
echo "#### applied.sh"; zsh "$D/applied.sh" $(ls "$D/ops" | sed 's/\.json$//')
