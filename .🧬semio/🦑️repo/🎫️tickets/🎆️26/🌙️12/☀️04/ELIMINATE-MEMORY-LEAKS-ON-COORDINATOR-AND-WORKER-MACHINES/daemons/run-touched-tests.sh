#!/bin/bash
# Runs the bun test files below the folders touched by the daemon leak fixes; log into the ticket's generated/daemons folder.
cd /Users/ueli/Documents/semio/🧰️framework || exit 2
B="🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
out="$1"
LC_ALL=en_US.UTF-8 find "$B/🌐️remote-execution/🛰️sidecar/🧪️tests" "$B/🌐️remote-execution/🚀️offload/🧪️tests/⏱️timeouts" "$B/🌐️remote-execution/🚀️offload/🚛️beyond-host" "$B/🌐️remote-execution/🚀️offload/🚦️admission" "$B/🌐️remote-execution/🚀️offload/🔬️checkout-test/🧪️tests" "$B/🕸️graph/📥️inference/📦️project-nodes/🌐️owner-pool" "🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🗺️topology/🧭️addresses" -path '*🧪️tests*' -name '🟦️.ts' 2>/dev/null | sed 's#^#./#' | tr '\n' '\0' | xargs -0 bun test --timeout 120000 > "$out" 2>&1
tail -6 "$out"; grep -a '^(fail)' "$out" | cut -c1-220
