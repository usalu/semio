#!/bin/sh
# usage: rest.sh SITE_SRC SNAPSHOT — brings what source.sh leaves out below `✏️s` and `🌎️hub`: assets from the snapshot and the dependency links of plan B.
src=${1:?} snapshot=${2:?}
for tree in ${TREES:-"✏️s" "🌎️hub"}; do
  rsync -a --ignore-existing --exclude='*.rs' --exclude='target/' --exclude='.cache/' --exclude='Cargo.*' "$snapshot/$tree/" "$src/$tree/"
  (cd "$HOME/.frz/planb/src" && find "$tree" -name node_modules -prune -print) | while IFS= read -r links; do [ -e "$src/$links" ] || { mkdir -p "$src/$(dirname "$links")"; cp -Rc "$HOME/.frz/planb/src/$links" "$src/$links"; }; done
done
chmod -R u+w "$src/✏️s" "$src/🌎️hub" 2>/dev/null; echo "[site] rest in place"
