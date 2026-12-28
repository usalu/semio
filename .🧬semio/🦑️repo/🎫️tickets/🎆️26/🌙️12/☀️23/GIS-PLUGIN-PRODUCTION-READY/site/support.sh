#!/bin/sh
# 🧵️ Rebuilds the shard worker and the shims from the copy's own TypeScript; run it whenever publish.sh wrote a new bridge, both belong to one state. Usage: support.sh
here="$(cd "$(dirname "$0")" && pwd)"
. "$here/env.sh"
"$bun" "$here/materialize.ts" support
