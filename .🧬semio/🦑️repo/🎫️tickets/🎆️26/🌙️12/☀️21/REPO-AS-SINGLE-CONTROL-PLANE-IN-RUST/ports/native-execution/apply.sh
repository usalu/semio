#!/bin/sh
# 🏃️ The native run slices as one turn: sh apply.sh check | files | apply --apply
here="$(cd "$(dirname "$0")" && pwd)"; cd "${TURN_ROOT:-/Users/ueli/Documents/semio}" || exit 2
list="0-options-env 0b-link-outputs 1-cases 2-engine-cache 3-engine-run 4-products-writer 5a-grant-shape 5-run 6-many 6b-default-parallel"
files() { for p in $list; do cat "$here/$p.patch"; done | grep -E '^(---|\+\+\+) [ab]/' | cut -c7- | cut -f1 | sort -u; }
steps() { for p in $list; do patch -p1 -f -s --no-backup-if-mismatch < "$here/$p.patch" >/tmp/native-apply.$$ 2>&1 && echo "$p ok" || { echo "$p FAIL"; head -5 /tmp/native-apply.$$; rm -f /tmp/native-apply.$$; return 1; }; done; rm -f /tmp/native-apply.$$; }
case "$1" in
files) files ;;
check) mini="$(mktemp -d)"; files | while IFS= read -r f; do [ -f "$f" ] && mkdir -p "$mini/$(dirname "$f")" && cp -c "$f" "$mini/$f"; done; cd "$mini" && steps; code=$?; echo "$mini"; exit $code ;;
apply) [ "$2" = --apply ] || { echo "writes to the live tree only with --apply"; exit 2; }; sh "$0" check >/dev/null || exit 1; steps ;;
*) echo "usage: sh apply.sh check | files | apply --apply"; exit 2 ;;
esac
