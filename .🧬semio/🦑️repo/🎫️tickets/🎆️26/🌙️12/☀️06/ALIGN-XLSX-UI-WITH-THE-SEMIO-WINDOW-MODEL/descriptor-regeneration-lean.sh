#!/bin/zsh
# 🧮️ Regenerates the committed stdio hub descriptor pairs one component at a time: emit with descriptor_is_fresh, replace the committed pair when it differs, re-run to confirm, delete the package's test binary.
T="/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
H="/Users/ueli/Documents/semio/🌎️hub/🧩️compositions/🗄️stdio"; B=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/build/debug/build
export MIN_DISK_GIB=12
L=(component image binary office media mesh bim pdf cad text semio); [ $# -gt 0 ] && L=($@)
typeset -A D=(component "$H/🧩️component" image "$H/🧩️extensions/🖼️image/🧩️component" binary "$H/🧩️extensions/🔢️binary/🧩️component" office "$H/🧩️extensions/💼️office/🧩️component" media "$H/🧩️extensions/🎵️media/🧩️component" mesh "$H/🧩️extensions/🔺️mesh/🧩️component" bim "$H/🧩️extensions/🏠️bim/🧩️component" pdf "$H/🧩️extensions/📘️pdf/🧩️component" cad "$H/🧩️extensions/🛠️cad/🧩️component" text "$H/🧩️extensions/🔤️text/🧩️component" semio "$H/🧩️extensions/🧿️semio/🧩️component")
run() { export CARGO_UNSTABLE_PROFILE_RUSTFLAGS=true; a=${1%-component}; "$T/hub-cargo.sh" "🌎️hub/🧩️compositions/🗄️stdio/🧩️component/📦️packages/🦀️rust" test --no-fail-fast -p $1 --lib --message-format short --config "profile.dev.package.$a.rustflags=[\"-Zthreads=1\",\"-Zmir-opt-level=0\",\"-Zshare-generics=y\",\"-Cdebuginfo=0\"]" --config "profile.test.package.$a.rustflags=[\"-Zthreads=1\",\"-Zmir-opt-level=0\",\"-Zshare-generics=y\",\"-Cdebuginfo=0\"]" -- descriptor_is_fresh --test-threads=1 2>&1 | grep -E "^\[DEBUG\]|^test |test result|^error|panicked|stale|FAILED|SIGTERM|signal"; echo "EXIT $1 ${pipestatus[1]}"; }
for n in $L; do
  p=semio-hub-stdio-$n-component; [ $n = component ] && p=semio-hub-stdio-component
  export SEMIO_DESCRIBE_EMIT_DIR="$T/🗑️generated/descriptors/$n"; rm -rf "$SEMIO_DESCRIBE_EMIT_DIR"; mkdir -p "$SEMIO_DESCRIBE_EMIT_DIR"
  echo "=== $n: emit"; for try in 1 2 3 4 5 6; do run $p | tee "$T/🗑️generated/last-run.txt"; grep -q "guard abort" "$T/🗑️generated/last-run.txt" || break; echo "RETRY $n after disk abort"; sleep 120; done
  e=($SEMIO_DESCRIBE_EMIT_DIR/*(N/)); c=$D[$n]
  if [ ${#e} -eq 1 ]; then
    for f in 🔣️.json 🛂️.descriptor.semio; do
      if cmp -s "$e[1]/$f" "$c/$f"; then echo "SAME $n $f"; else cp "$e[1]/$f" "$c/$f" && echo "REPLACED $c/$f"; fi
    done
    unset SEMIO_DESCRIBE_EMIT_DIR; echo "=== $n: confirm"; run $p
  else echo "NO EMIT for $n"; fi
  find $B/$p -type f -perm +111 -not -name "*.so" -not -name "*.dylib" -delete 2>/dev/null
  [ -n "$CLEAN" ] && (cd $B && setopt nullglob && rm -rf semio-hub-stdio-$n semio-hub-stdio-$n-component semio-s-artifact-stdio-$n semio-s-artifact-stdio-$n-*)
done
echo "=== ALL DONE"
