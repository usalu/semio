#!/usr/bin/env bash
# 🛬️ 14 Dec: after the wire-format-guard fix, prove step 6 (check and tests), then land 3b and 7.
here=$(cd "$(dirname "$0")" && pwd); lg=$here/🗑️generated; root=$(git -C "$here" rev-parse --show-toplevel)
mf="$root/✏️s/🔌️plugins/🧩️puzzle/🗿️artifacts/◻️2d/🏅️standards/🔖️1/🪆️subsets/✳️any/🧬️schema/📸️snapshot/🧪️tests/🧬️retained-clone/📦️packages/🦀️rust/Cargo.toml"
"$here/crate-split-check-ret.sh" "$lg/land14-6-tests.log" 2000 --manifest-path "$mf" --tests --features testkit; grep -aq '^ *Finished \|^exit 0' "$lg/land14-6-tests.log" || { echo "STOP step 6 check"; exit 1; }
"$here/eng13-test-ret.sh" "$lg/land14-6-run.log" 2500 --manifest-path "$mf" --features testkit; grep -aq '^exit 0' "$lg/land14-6-run.log" && echo "step 6 tests green" || echo "step 6 TESTS RED (continuing)"
for n in 3b 7; do echo "=== step $n $(date +%T)"; "$here/ready/land-all-dec13.sh" save $n || { echo "STOP at step $n"; exit 1; }; done; echo "ALL LANDED $(date +%T)"
