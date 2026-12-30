#!/bin/sh
# 🧊️ norm-sync-all.sh [norm…]: syncs the norms' own folders from live into ~/norm-frozen; foreign parts stay out by three-way merge (norm-foreign-overlay.py), later edits of our sessions arrive.
# 🚫️ A norm whose live folder declares a module twice or has a Cargo.toml that does not parse is refused and not synced; the file is named.
# 🔎️ --check [norm…]: changes nothing; checks the frozen tree for the same two faults and for unresolved app-surface names (run by web-core.sh and web-core-native.sh before the cores start).
# Shared norm files are not synced here. Do not run it while a build or check reads the frozen tree. NORM_FROZEN=<folder> rehearses on a copy.
# @see ./norm-tree-check.py
set -u
here=$(cd "$(dirname "$0")" && pwd); live=$(cd "$here/../../../../../../.." && pwd)
frozen=${NORM_FROZEN:-$HOME/norm-frozen}; python="$live/.venv/bin/python"
check() { "$python" -I -B "$here/norm-tree-check.py" "$@"; }
overlay() { "$python" -I -B "$here/norm-foreign-overlay.py" "$@"; }
only_check=; [ "${1:-}" != --check ] || { only_check=1; shift; }
[ $# -gt 0 ] || set -- en1990 en1991 en1992 en1993 en1994 en1995 en1996 en1997 en1998 en1999 din18599 din16798 din4108 iso16757 vdi3805
failed=0
if [ -z "$only_check" ]; then
  for norm in "$@"; do
    if ! found=$(check "$live" modules "$norm"); then
      printf 'REFUSED %s, not synced:\n%s\n' "$norm" "$found"; failed=1; continue
    fi
    overlay save "$norm" >/dev/null && "$python" -I -B "$here/norm-frozen-sync.py" sync "$norm" && overlay restore "$norm" | { grep -v '^foreign ' || true; } || { echo "FAILED $norm"; failed=1; continue; }
    overlay list "$norm" | sed -e 's/^foreign [a-z ]* copy /  held back: /' -e 's/^foreign new file /  held back (new): /' -e 's|/🏅️standards/🔖️1/🪆️subsets/✳️any||'
  done
fi
check "$frozen" modules "$@" || failed=1
check "$frozen" names "$@" || failed=1
[ "$failed" -eq 0 ] && echo "norm-sync-all: OK" || echo "norm-sync-all: FAILED"
exit "$failed"
