#!/bin/zsh
# 🧮️ Native descriptor emission, one package at a time: runs each stdio component's `descriptor_is_fresh` test with SEMIO_DESCRIBE_EMIT_DIR so the assembled pair is written under the ticket's generated folder (the test then reports staleness against the committed pair). No wasm build. The package's own test binary is deleted afterwards to keep the shared target small (free disk >= 30 GiB).
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
export SEMIO_DESCRIBE_EMIT_DIR="$T/🗑️generated/descriptors"; mkdir -p "$SEMIO_DESCRIBE_EMIT_DIR"
B=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/build/debug/build
L=(component image binary office semio media mesh bim pdf cad text); [ $# -gt 0 ] && L=($@)
for n in $L; do
  p=semio-hub-stdio-$n-component; [ $n = component ] && p=semio-hub-stdio-component
  echo "=== $p"
  "$T/hub-cargo.sh" "🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust" test --no-fail-fast -p $p --lib --message-format short -- descriptor_is_fresh --test-threads=1 2>&1 | grep -vE "warning|^ +[0-9]+ [|+-]|^ *[|=]|^$|help:|note:|-->"
  echo "=== EXIT $p ${pipestatus[1]}"
  for d in $B/${p//-/_}*(N) $B/$p/*/out/*(N); do :; done
  find $B/$p -type f -perm +111 -not -name "*.so" -not -name "*.dylib" -delete 2>/dev/null
done
