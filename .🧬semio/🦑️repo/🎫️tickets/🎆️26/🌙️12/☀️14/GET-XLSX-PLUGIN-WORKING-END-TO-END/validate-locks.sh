#!/bin/bash
# Checks one workspace after the other with a locked, offline `cargo metadata` through the repo ingress; prints one verdict line each.
cd "$(git --no-optional-locks rev-parse --show-toplevel)" || exit 1
root="$PWD"
log="$root/$(dirname "${BASH_SOURCE[0]#$root/}")/🗑️generated"
index=0
for workspace in "$@"; do
  index=$((index + 1))
  if (cd "$root/$workspace" && repo cargo --store=shared --configuration=prototype -- metadata --locked --offline --format-version=1 >/dev/null 2>"$log/metadata-$index.err"); then
    echo "OK   $workspace"
  else
    echo "FAIL $workspace :: $(grep -vE '^\[|^Waiting' "$log/metadata-$index.err" | grep -iE 'error|locked|caused|unknown|failed to' | head -4 | tr '\n' ' ' | cut -c1-600)"
  fi
done
