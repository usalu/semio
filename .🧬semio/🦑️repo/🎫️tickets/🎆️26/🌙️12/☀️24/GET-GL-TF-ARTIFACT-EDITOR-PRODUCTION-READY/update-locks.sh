#!/bin/zsh
# 🔒️ Brings every Cargo lock named in the list file in step with its manifests, offline, one at a time.
ticket=${0:A:h}
cd "$ticket/../../../../../../.."
list=${1:-$ticket/🗑️generated/build/locks.txt}
while IFS= read -r lock; do
  print "== $(date +%T) $lock"
  SEMIO_LANGUAGE=en repo cargo --store=shared --configuration=prototype -- update --workspace --offline --manifest-path "${lock%.lock}.toml" </dev/null 2>&1 | tail -12
done < "$list"
print "done $(date +%T)"
