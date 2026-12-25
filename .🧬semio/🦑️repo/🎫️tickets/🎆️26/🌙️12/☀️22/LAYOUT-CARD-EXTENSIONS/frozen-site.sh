#!/bin/sh
# 🧊️ Runs the page steps of site.sh inside the frozen workspace, so page and component come from the same sources: frozen-site.sh <step>...
T=$(cd "$(dirname "$0")" && pwd -P); LIVE=$(cd "$T/../../../../../../.." && pwd -P); F="$HOME/.lfz"; R=${T#"$LIVE"/}
FLOW=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️20/GET-FLOW-PLUGIN-WORKING-END-TO-END"
mkdir -p "$F/$R" "$F/$FLOW"; printf %s "$LIVE" > "$F/.kept-live"
cp "$T"/site.sh "$T"/site-*.ts "$F/$R/"; cp "$LIVE/$FLOW/stage.ts" "$LIVE/$FLOW/pages-server.mjs" "$F/$FLOW/"
sed -i.bak 's/"🌎️hub"\]) for/"🌎️hub"].filter(top => existsSync(join(APP, top)))) for/' "$F/$FLOW/stage.ts"
P="$LIVE/.cache/b/p/m"; for part in browser/release/modules browser/release/tools canvas/release infinite/release a products.json; do [ ! -e "$P/$part" ] || { mkdir -p "$F/.cache/b/p/m/$(dirname "$part")"; rsync -a --delete "$P/$part" "$F/.cache/b/p/m/$(dirname "$part")/"; }; done
B=$(ls "$HOME"/Library/Caches/semio/runtimes/bun/*/bun | head -1); export PATH="$(dirname "$B"):$PATH" LC_ALL=en_US.UTF-8
exec sh "$F/$R/site.sh" "$@"
