#!/bin/sh
# 🧊️ Stack E (generation3d product gaps and content references), applied only once stack D compiles and its native tests are green. Usage: sh <this file> [--check] (--check dry-runs the stacks not yet applied together)
here=$(dirname "$0")
eval "$(sed -n '/^PATCHES_B="/,/^"/p' "$here/apply-b.sh")"
eval "$(sed -n '/^PATCHES_C="/,/^"/p' "$here/apply-c.sh")"
eval "$(sed -n '/^PATCHES_D="/,/^"/p' "$here/apply-d.sh")"
# >>> PATCH LIST E: in apply order; a trailing "?" means only if the file exists.
PATCHES_E="
3d:200-variable-fillet-notice?
3d:201-full-round-blends?
3d:202-point-loop-repairs?
3d:203-tessellation-notices?
3d:204-coincident-supports?
3d:421-step-import-law?
3d:420-preview-off?
3d:422-inspection-outputs?
3d:423-3d-retained-wires?
3d:424-view-framing?
3d:440-content-delivery-contract?
3d:441-content-delivery-native-store?
3d:442-content-delivery-web-shell?
3d:443-content-delivery-wgpu-shell?
3d:444-guest-blobs-headless-hosts?
3d:430-hub-byte-admission?
3d:431-hub-announced-byte-files?
3d:425-3mf-codec?
3d:426-3mf-export-import?
2d:e1-preview-shown?
2d:e4-selection-sync?
2d:e2-operator-inputs?
2d:e3-export-and-run?
3d:450-node-bypass-and-disable?
2d:e5-inspector-inputs?
flow:20-playbook-export-and-texts?
"
# <<< PATCH LIST E
if [ ! -e "$here/applied-d.stamp" ]; then
  [ "${1:-}" = --check ] || { printf '%s\n' "apply stack D (apply-d.sh) first" >&2; exit 1; }
  [ -e "$here/applied-c.stamp" ] || PATCHES_C="$PATCHES_C $PATCHES_D"
  [ -e "$here/applied-c.stamp" ] && PATCHES_C="$PATCHES_D"
  PATCHES_C="$PATCHES_C $PATCHES_E"
  export PATCHES_B PATCHES_C
  exec sh "$here/apply-all.sh" --check
fi
[ -e "$here/applied-e.stamp" ] && { printf '%s\n' "refusing to run twice: $here/applied-e.stamp exists" >&2; exit 1; }
for entry in $PATCHES_E; do
  case "$entry" in 3d:*) folder=$here ;; 2d:*) folder=$here/../generation2d-next ;; flow:*) folder=$here/../flow-extensions-next ;; *) printf 'bad patch list entry: %s\n' "$entry" >&2; exit 1 ;; esac
  name=${entry#*:}
  case "$name" in *\?) name=${name%?}; [ -f "$folder/$name.patch" ] || continue ;; esac
  patch -p1 -f -F0 -E --dry-run -i "$folder/$name.patch" >/dev/null || { printf 'rejected, nothing further applied: %s\n' "$folder/$name.patch" >&2; exit 1; }
  [ "${1:-}" = --check ] && continue
  patch -p1 -f -F0 -E -i "$folder/$name.patch" || exit 1
done
[ "${1:-}" = --check ] || date > "$here/applied-e.stamp"
