# Usage: sh merge/live-all.sh  runs lib, compliance_gate and (after the surface inventory) surface_render of the six norm plugins one build at a time
N="$(cd "$(dirname "$0")/.." && pwd)"; R=/Users/ueli/Documents/semio; done_plugins=""
ALL="energy product-data eurocode eurocode-ground eurocode-structural eurocode-materials"
room() {
  [ "$(df -m /System/Volumes/Data | awk 'NR==2{print $4}')" -ge 6144 ] && return
  for p in $done_plugins; do
    find "$R"/.cache/b/r/m/u/l/*/debug/build/semio-hub-norm-$p/*/out -type f -perm +111 ! -name '*.dylib' ! -name '*.rlib' -print -delete 2>/dev/null | sed 's/^/freed /'
  done
  echo "free after cleanup: $(df -m /System/Volumes/Data | awk 'NR==2{print $4}') MB"
}
run() {
  room; log="$N/🗑️generated/live-$2.txt"; x="$1"; shift 2
  echo "start $log $(date +%H:%M)"
  ( cd "$N" && PLUGINS="$x" SEMIO_NORM_DESCRIPTOR_OUTPUT="$N/🗑️generated/live-descriptors" sh check.sh "$log" test "$@" --no-fail-fast -- --test-threads=1 )
  grep -E "^test result|^error: could not compile|No space|\.\.\. FAILED$|^exit" "$log" | cut -c1-200 | head -30
}
for p in $ALL; do
  [ "$p" = energy ] || run $p $p-lib --lib
  run $p $p-gate --test compliance_gate
  done_plugins="$done_plugins $p"
done
missing=""; for p in $ALL; do [ -f "$N/🗑️generated/live-descriptors/norm-$p/🔣️.json" ] || [ -f "$N/🗑️generated/live-descriptors/$p/🔣️.json" ] || missing="$missing $p"; done
if [ -n "$missing" ]; then echo "descriptors missing:$missing; surface_render not run"; exit 1; fi
python3 "$N/surface-inventory.py" "$N/🗑️generated/live-descriptors" "$R" || exit 1
for p in $ALL; do run $p $p-surface --test surface_render; done
echo ALL DONE
