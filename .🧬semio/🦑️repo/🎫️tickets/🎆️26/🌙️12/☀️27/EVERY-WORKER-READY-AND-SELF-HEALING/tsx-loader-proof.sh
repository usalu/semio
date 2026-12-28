#!/usr/bin/env bash
# One staged promotion of the sealed front door by the builder of the overlay of live plus the TSX loader stage. The overlay's cache link to the live tools is replaced by an empty folder of its own (only the link is removed), then `tsx-loader-proof.ts` checks again that nothing live can be written.
set -euo pipefail
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_LANGUAGE=en
T="$(cd "$(dirname "$0")" && pwd)"
LIVE=/Users/ueli/Documents/semio
S="$HOME/.local/share/semio/tsx-loader-stage"
O="$HOME/.l/3f08/st-agent-$(printf %s "$S" | shasum -a 256 | cut -c1-6)"
P="$HOME/.local/share/semio/tsx-loader-proof/store-$(date +%H%M%S)"
C="$O/.🧬semio/🦑️repo/⚡️cache"
[ -d "$O" ] || { echo "no overlay $O"; exit 3; }
if [ -L "$C" ]; then unlink "$C"; mkdir "$C"; fi
(cd "$S/tree" && find . -type f -print0 | while IFS= read -r -d '' f; do cmp -s "$f" "$O/$f" || { echo "overlay differs: $f"; exit 4; }; done)
cd "$O"
exec nice -n 15 "$HOME/.bun/bin/bun" "$T/tsx-loader-proof.ts" "$O" "$P" "$LIVE"
