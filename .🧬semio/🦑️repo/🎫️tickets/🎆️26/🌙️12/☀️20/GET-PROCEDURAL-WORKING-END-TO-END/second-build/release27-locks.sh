#!/bin/bash
# 🔒️ Refreshes the locks of the release tree, the workspaces the first fleet check needs first. Usage: release27-locks.sh [<workspace>...]
set -u
here="$(cd "$(dirname "$0")" && pwd)"; ticket="$(dirname "$here")"; root="$(cd "$ticket/../../../../../../.." && pwd)"; tree="$(cat "$here/release27.txt")"; out="$ticket/🗑️generated/second-build/release27-locks"; mkdir -p "$out"
export SEMIO_LANGUAGE=en SEMIO_BUILD_MODE=prototype SEMIO_OFFLOAD=never SEMIO_REPO_SELF_REINSTALL=off
if [ $# -eq 0 ]; then
  set -- "🌎️hub" "✏️s/🔌️plugins/🌊️flow/🧩️extensions/🖍️draw"
  while IFS= read -r folder; do case "$folder" in *🖍️draw) ;; *) set -- "$@" "$folder" ;; esac; done < <(cd "$tree" && for manifest in "✏️s/🔌️plugins/🌊️flow/🧩️extensions"/*/Cargo.toml "✏️s/🔌️plugins/📖️playbook/🧩️extensions"/*/Cargo.toml; do dirname "$manifest"; done)
  set -- "$@" "✏️s" "." "🧰️framework"
fi
for workspace in "$@"; do
  if (cd "$root" && repo cargo --store=shared --configuration=prototype -- update --workspace --manifest-path "$tree/$workspace/Cargo.toml") > "$out/$(printf '%s' "$workspace" | tr '/' '_').log" 2>&1 < /dev/null; then echo "lock $workspace ok $(date +%T)"; else echo "lock $workspace FAILED $(date +%T)"; grep -E '^error' -A12 "$out/$(printf '%s' "$workspace" | tr '/' '_').log" | head -30; fi
done
