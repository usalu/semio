#!/bin/zsh
# 🛬️ Trial and write of several people inside one grant, one after the other: lands.sh <id>… runs `try.sh` and, when it made a copy, `land.sh` (which refuses unless gate and light proof are clean).
for a in "$@"; do echo "#### $a"; zsh "${0:A:h}/try.sh" "$a" | grep -E "REFUSED|HARD|hard findings|silhouette:|validate:|sweep:|!" | cut -c1-300; zsh "${0:A:h}/land.sh" "$a" 2>&1 | tail -3 | cut -c1-300; done
