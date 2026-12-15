#!/bin/zsh
# 🧳️ Lands the declared fixes of object clips (./fixes/<asset id>.ts) one asset after the other inside the worker grant: objects.sh <asset id>…; per asset the digest before, the declaration (written only when the rule fails nowhere, validateAsset reports nothing new and the file did not change meanwhile), the gate, and the digest after.
source "${0:A:h}/env.sh"; cd "$R"
for id in "$@"; do
  f=$(ls "$C"/*/$id/🔣️.json)
  echo "== $id before $(shasum -a 256 < "$f" | cut -c1-16)"
  "$B" "$L/declare.ts" --asset $id --write 2>&1 | cut -c1-400
  "$B" "$L/gate.ts" $id 2>&1 | cut -c1-400
  echo "   after $(shasum -a 256 < "$f" | cut -c1-16)"
done
