#!/bin/bash
# 🔒️ Brings the Cargo.lock of every play pass workspace up to date with its path crates (the sanctioned `repo cargo update --workspace`), 4 at a time, so `--locked` builds on the workers pin the same lock.
cd "$(git rev-parse --show-toplevel)" || exit 2
TICKET="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"; NATIVE="$TICKET/🗑️generated/play-native"; OUT="$TICKET/🗑️generated/remote-cargo"
{ echo "🌎️hub"; echo "🌎️hub/🧩️compositions/🧩️puzzle/🧩️component/📦️packages/🦀️rust"; while IFS=$'\t' read -r n m a; do case "$n" in p-1[0-9]|p-2[0-9]) dirname "${m#"$PWD"/}";; esac; done < "$NATIVE/passes2.list"; } | sort -u | xargs -P 4 -I{} bash -c 'env -u SEMIO_SEALED_PARTITION_PIN -u SEMIO_SEALED_PARTITION_DIGEST -u SEMIO_SEALED_PARTITION_ROOT -u SEMIO_SEALED_WORKSPACE_ROOT repo cargo --store=shared --configuration=release -- update --workspace --manifest-path "$1/Cargo.toml" > "'"$OUT"'/lock-$(echo "$1" | cksum | cut -d" " -f1).out" 2>&1; echo "$? $1" >> "'"$OUT"'/locks.txt"' _ {}
echo finished >> "$OUT/locks.txt"
