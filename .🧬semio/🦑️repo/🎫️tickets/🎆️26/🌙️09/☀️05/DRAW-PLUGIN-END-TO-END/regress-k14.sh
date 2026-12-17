#!/bin/sh
# 🧪️ Regression pass of the edited crates and the whole store test package under the 2000 MB plain-rustc grant.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️05/DRAW-PLUGIN-END-TO-END"
for p in semio-os-store-tests-01 semio-framework-value-snapshot-read semio-plugin-instance-typed-ops semio-plugin-window-config; do
  sh "$T/cargo-granted-test-store.sh" "$p" "" > "$T/🗑️generated/regress-$p.log" 2>&1
  echo "$p exit $? $(grep -aE '^test result' "$T/🗑️generated/regress-$p.log" | awk '{p+=$4;f+=$6} END{print "passed",p,"failed",f}')" >> "$T/🗑️generated/regress-k14.status"
done
echo done >> "$T/🗑️generated/regress-k14.status"
