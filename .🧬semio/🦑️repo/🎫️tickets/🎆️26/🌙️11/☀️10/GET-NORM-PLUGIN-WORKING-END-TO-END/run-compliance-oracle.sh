#!/bin/sh
D=$(dirname "$0")
O="✏️s/🔌️plugins/📕️norm/⚖️compliance"
for c in 🌍️i18n-mutations 🌐️i18n-sinks 🏷️binary-tags 📍️check-stations 📏️path-budget 🔖️handle-paths 🔖️ndp-adoption 🔖️ndp-library-evidence 🔖️ndp-registry-law 🔖️ndp-registry 🧭️ownership 🧱️source-budget 🧷️kind-kebab 🩹️remedy-law; do
  n="co-$(echo $c | tr -cd 'a-z0-9')"
  "$D/run-norm-case.sh" quick oracle "$O" "$c" "$n"
  echo "$c $n $(grep '^\[test\]' $D/🗑️generated/$n.out | head -1)" >> "$D/🗑️generated/co-oracle-summary.txt"
done
