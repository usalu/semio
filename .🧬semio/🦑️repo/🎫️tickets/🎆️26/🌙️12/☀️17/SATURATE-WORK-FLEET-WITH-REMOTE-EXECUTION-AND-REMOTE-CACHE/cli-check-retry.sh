#!/bin/bash
# reruns the launcher crate check on capacity tempfails only; log 🗑️generated/offline-grow/cli-check-N.txt
cd /Users/ueli/Documents/semio; G="$(cd "$(dirname "$0")" && pwd)/🗑️generated/offline-grow"
for i in 1 2 3 4 5 6 7 8; do
  env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=prototype -- check -p semio-framework-repo-cli --message-format short > "$G/cli-check-$i.txt" 2>&1; rc=$?
  [ $rc = 0 ] && break
  grep -q "admission-tempfail" "$G/cli-check-$i.txt" || break
done
echo "rc $rc after $i" >> "$G/cli-check-done.txt"
