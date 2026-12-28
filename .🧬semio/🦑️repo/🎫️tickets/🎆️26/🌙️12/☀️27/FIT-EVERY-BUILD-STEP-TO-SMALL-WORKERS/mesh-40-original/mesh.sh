#!/bin/sh
dir=$(cd "$(dirname "$0")" && pwd)
PATH="$HOME/.local/bin:$HOME/.bun/bin:/usr/local/bin:/opt/homebrew/bin:$PATH"
export PATH
if [ "$1" = serve ]; then exec >>"$dir/service.log" 2>&1; fi
source=$(sed -n 's/.*"source":"\([^"]*\)".*/\1/p' "$dir/origin.json" 2>/dev/null)
heal() { if [ "$1" = serve ] && [ -n "$source" ] && [ -f "$source/🧩️gate-closure/🟨️.mjs" ]; then "$2" "$source/🧩️gate-closure/🟨️.mjs" heal "$dir" "$source" >/dev/null 2>&1; fi; }
recorded=$(cat "$dir/runtime" 2>/dev/null)
if [ -n "$recorded" ] && [ -x "$recorded" ]; then heal "$1" "$recorded"; exec "$recorded" "$dir/mesh.mjs" "$@"; fi
for candidate in $(ls -td "$HOME/Library/Caches/semio/runtimes/bun"/*/bun "${XDG_CACHE_HOME:-$HOME/.cache}/semio/runtimes/bun"/*/bun 2>/dev/null) "$(command -v bun)" "$(command -v node)"; do
  if [ -n "$candidate" ] && [ -x "$candidate" ]; then heal "$1" "$candidate"; exec "$candidate" "$dir/mesh.mjs" "$@"; fi
done
echo '{"ok":false,"notice":{"key":"mesh.runtime-missing","en":"no runtime for the mesh","de":"keine Laufzeit für das Netz"}}'
exit 127
