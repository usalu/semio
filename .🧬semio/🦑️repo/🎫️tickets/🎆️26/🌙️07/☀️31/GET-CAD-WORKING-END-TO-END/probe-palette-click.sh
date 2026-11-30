#!/bin/sh
# 🖱️ Runs the palette click probe per mode (MODES, default fast slow pane), one browser turn each, retrying a killed browser launch.
T="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"; BUN=$(ls ~/Library/Caches/semio/runtimes/bun/*/bun | head -1)
rm -f "$T/🗑️generated/ppc-done"
for m in ${MODES:-fast slow pane}; do
  for try in 1 2 3 4 5 6; do
    MODE=$m timeout 900 sh "$T/browser-turn.sh" "$BUN" "$T/probe-palette-click.ts" en > "$T/🗑️generated/ppc-$m.log" 2>&1
    grep -q "SIGKILL\|browser has been closed" "$T/🗑️generated/ppc-$m.log" || break; sleep 20
  done
done
echo done > "$T/🗑️generated/ppc-done"
