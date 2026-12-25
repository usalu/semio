#!/bin/sh
# Lock stage (workspace members only) for the combined copy ~/.frz/ccx, then the one-job library check of the BIM model workspace.
T=$(cd "$(dirname "$0")" && pwd)
export SNAPSHOT="${SNAPSHOT:-$HOME/.frz/ccx}"
L="$T/🗑️generated/converge"
mkdir -p "$L"
for w in '✏️s/🔌️plugins/🏙️bim/🗿️artifacts/🏢️model' '✏️s' '🌎️hub'; do
  n=$(basename "$w")
  sh "$T/converge-check-snapshot.sh" cargo update --workspace --manifest-path "$w/Cargo.toml" >"$L/lock-$n.log" 2>&1
  echo "lock $n exit $?"
done
sh "$T/converge-check-snapshot.sh"
