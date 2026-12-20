#!/bin/sh
# Prints the per-worker sign-in table from the published accounts records (no emails exist in them).
set -eu
here=$(cd "$(dirname "$0")" && pwd)
root=$(cd "$here/../../../../../../.." && pwd)
exec repo "$root/🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/👷️worker-status/🟨️accounts.mjs" logins "${1:-/Users/Shared/semio-store}" --language "${2:-en}"
