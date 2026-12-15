#!/bin/sh
# 🩹️ Restores the files a stale replay keeps regressing to their HEAD blobs, then starts the PDF playground at once so its source snapshot captures a consistent tree.
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
cd "$ticket/../../../../../../.."
run=${1:?run number}
while IFS= read -r file; do
  [ -n "$file" ] || continue
  if ! git show "HEAD:$file" | cmp -s - "$file"; then git show "HEAD:$file" > "$file"; echo "restored $file"; fi
done <<'LIST'
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🗃️document/🗄️document-archive-load/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📨️dispatch/📥️staging/📤️emit/🦀️.rs
🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/📥️staging/🚪️ingress/🦀️.rs
🧰️framework/🔨️modules/🚪️io/💾️binary/📸️snapshot/🦀️.rs
🧰️framework/🔨️modules/🚪️io/🔤️base64/🦀️.rs
🧰️framework/🔨️modules/📡️replication/📡️wire/🕹️interaction/🦀️.rs
🧰️framework/🔨️modules/🖱️ui/🎬️scene/🛤️lanes/🟦️.ts
LIST
SEMIO_LANGUAGE=en exec timeout 9000 repo ./📜️script.ts dev playground stdio-pdf-1-7 react prototype > "$ticket/🗑️generated/r0114/playground-en-$run.log" 2>&1
