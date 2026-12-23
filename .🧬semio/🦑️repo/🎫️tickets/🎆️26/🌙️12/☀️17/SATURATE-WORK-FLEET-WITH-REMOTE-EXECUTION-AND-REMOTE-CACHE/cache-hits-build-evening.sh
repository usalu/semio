#!/bin/sh
# 🌙️ Builds the evening stage from its members onto the live tree, adds the repairs of type errors that are already live, and type checks it without an overlay. Run from the checkout root.
set -e
here="$(cd "$(dirname "$0")" && pwd)"
stages="$HOME/.local/share/semio"
out="$stages/cache-hits/stage-evening"
rm -rf "$out"
python3 -I "$here/cache-hits-merge-stages.py" "$out" "$stages/disk-stage/unit-cache-unsupported" "$stages/disk-stage/nested-repo-seal" "$stages/disk-stage/content-store" "$stages/implementation-digest-1-stage" "$stages/rust-wait-stage" "$stages/cache-hits/stage-spoolpin" "$stages/held-diagnosis-stage" "$stages/actioncache-read-stage" "$stages/flaky-rerun-stage" | grep -v '^merged'
python3 -I "$here/cache-hits-repair-types.py" "$out"
"$(ls -d "$HOME"/Library/Caches/semio/runtimes/bun/90987a3a*/bun)" "$here/offload-saturation-quick-check.ts" "$out"
