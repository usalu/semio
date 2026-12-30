#!/bin/zsh
# entry-tests.sh <test file below 🥾️entry/🧪️tests> ...: runs tests of entry-guard-stage in the sandbox of entry-box.sh, on a copy of the shared-worktree module with the stage laid over it.
# ENTRY_STAGE=<stage> and ENTRY_FOLDER=<folder below shared-worktree> run the tests of another stage or folder the same way.
# ENTRY_TIMEOUT=<ms> is the limit of a test that sets none of its own; the default of five seconds is too short on the loaded hub.
# The four banned entry tests may run only this way (banned-tests.md).
R=/Users/ueli/Documents/semio; H=${0:A:h}; B=$HOME/.local/share/semio/entry-tests-box/box; S=$HOME/.local/share/semio/${ENTRY_STAGE:-entry-guard-stage}/tree; F=${ENTRY_FOLDER:-🔁️replica/🥾️entry/🧪️tests}; M="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree"
BUN=/Users/ueli/Library/Caches/semio/runtimes/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun
NW="${0:A:h}/../FIT-EVERY-BUILD-STEP-TO-SMALL-WORKERS/no-write-to-live.sh"; [[ -x $NW ]] || { echo "no lock against writes into live, nothing ran"; exit 9; }
mkdir -p "$B/bin" "$B/tree/${M:h}"; "$NW" /usr/bin/rsync -a --delete "$R/$M" "$B/tree/${M:h}/"
for f in "🧰️framework/🔨️modules" "🧰️framework/📦️packages" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library" "🧰️framework/🛍️products/🦑️repo/🔨️modules/💻️client" "🧰️framework/🛍️products/🦑️repo/🔨️modules/🚧️blockers"; do mkdir -p "$B/tree/$f"; "$NW" /usr/bin/rsync -a --prune-empty-dirs --exclude='🧪️tests/' --exclude='🧫️fixtures/' --exclude='🗑️generated/' --exclude='node_modules/' --exclude='target/' --include='*/' --include='*.ts' --include='*.mjs' --include='*.mts' --include='*.json' --include='*.sh' --include='*.py' --exclude='*' "$R/$f/" "$B/tree/$f/"; done
I="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build/🏡️resident/🧪️tests/🔏️identity"; mkdir -p "$B/tree/$I"; "$NW" /usr/bin/rsync -a "$R/$I/" "$B/tree/$I/"
"$NW" /usr/bin/rsync -a "$S/" "$B/tree/"; "$NW" ln -sfn "$R/node_modules" "$B/tree/node_modules"; cp -c "$HOME/.local/share/semio/node/v24.22.3/bin/node" "$B/bin/node" 2>/dev/null; cp -c "$BUN" "$B/bin/bun" 2>/dev/null
for t in "$@"; do echo "== $(date +%T) $t"; TRIAL_LIMIT=${TRIAL_LIMIT:-1500} "$H/entry-box.sh" "$B/bin/bun" test --timeout "${ENTRY_TIMEOUT:-60000}" "$B/tree/$M/$F/$t" > "$B/../last.log" 2>&1; echo "exit $?"; grep -aE "\(fail\)|^ *[0-9]+ (pass|fail)|error:|left its group|still running|TIME LIMIT|Cannot find" "$B/../last.log" | head -40 | cut -c1-260; cp "$B/../last.log" "$B/../$(echo $t | tr '/' '_').log"; done; date +%T
