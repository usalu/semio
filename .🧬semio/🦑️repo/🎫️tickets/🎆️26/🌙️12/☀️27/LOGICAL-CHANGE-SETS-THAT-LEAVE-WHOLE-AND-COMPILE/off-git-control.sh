#!/bin/sh
# usage: through hub-slot.py. The three files that failed over tests-off-git-stage, with live's own texts: m18-packed-protocol-stage does not touch them.
cd "${0%/.🧬semio/*}" || exit 9
R="🧰️framework/🛍️products/🦑️repo/🔨️modules/🤝️shared-worktree/🔁️replica"
nice -n 10 repo --language=en stage test "$HOME/.local/share/semio/m18-packed-protocol-stage" -- "$R/🔀️merge/🧪️tests/🟦️.ts" "$R/🧲️adopt/🧪️tests/🟦️.ts" "$R/🧪️tests/🌿️git.ts"; echo "CONTROL EXIT $?"
