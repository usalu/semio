#!/bin/sh
# 🚀️ Stack D (work per command independent of graph size), applied only once stack C compiles and its native tests are green. Usage: sh <this file> [--check] (--check dry-runs the stacks not yet applied together)
here=$(dirname "$0")
eval "$(sed -n '/^PATCHES_B="/,/^"/p' "$here/apply-b.sh")"
eval "$(sed -n '/^PATCHES_C="/,/^"/p' "$here/apply-c.sh")"
# >>> PATCH LIST D: in apply order.
PATCHES_D="
2d:d2-3d-replay-rules
"
# <<< PATCH LIST D
if [ ! -e "$here/applied-c.stamp" ]; then
  [ "${1:-}" = --check ] || { printf '%s\n' "apply stack C (apply-c.sh) first" >&2; exit 1; }
  PATCHES_C="$PATCHES_C $PATCHES_D"
  export PATCHES_B PATCHES_C
  exec sh "$here/apply-all.sh" --check
fi
[ -e "$here/applied-d.stamp" ] && { printf '%s\n' "refusing to run twice: $here/applied-d.stamp exists" >&2; exit 1; }
for entry in $PATCHES_D; do
  diff="$here/../generation2d-next/${entry#2d:}.patch"
  patch -p1 -f -F0 -E --dry-run -i "$diff" >/dev/null || { printf 'rejected, nothing further applied: %s\n' "$diff" >&2; exit 1; }
  [ "${1:-}" = --check ] && continue
  patch -p1 -f -F0 -E -i "$diff" || exit 1
done
[ "${1:-}" = --check ] || date > "$here/applied-d.stamp"
