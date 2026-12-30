#!/bin/sh
# 📦️ Applies only 413-inference-pack to the live tree, with a dry run and a backup, then takes it out of stack B. Usage, from the repository root: sh <this file> [--check]
set -u
die() { printf '%s\n' "$1" >&2; exit 1; }
here=$(cd "$(dirname "$0")" && pwd) || die "cannot find the patch folder"
diff="$here/413-inference-pack.patch"; stamp="$here/applied-413.stamp"
[ -f "$diff" ] || die "missing patch: $diff"
[ -e "$stamp" ] && die "refusing to run twice: $stamp exists"
[ -e Cargo.toml ] && [ -d "✏️s" ] || die "run from the repository root"
patch -p1 -f -F0 -E --dry-run -i "$diff" || die "dry run failed, nothing was changed"
[ "${1:-}" = "--check" ] && exit 0
keep="$here/../🗑️generated"; mkdir -p "$keep" || die "cannot prepare the backup"
archive="$keep/apply-backup-413-$(date +%Y%m%d-%H%M%S)"
awk '/^--- / { old = $0; next } /^\+\+\+ / && old != "" { for (i = 0; i < 2; i++) { line = i ? $0 : old; line = substr(line, 5); sub(/\t.*$/, "", line); sub(/^[^\/]*\//, "", line); print line } } { old = "" }' "$diff" | sort -u > "$archive.files"
while IFS= read -r file; do [ -f "$file" ] && printf '%s\n' "$file"; done < "$archive.files" > "$archive.present"
tar -czf "$archive.tgz" -T "$archive.present" || die "cannot back up the touched files, nothing was applied"
rm -f "$archive.present"
printf 'backup: %s.tgz\n' "$archive"
(set -C; date > "$stamp") 2>/dev/null || die "refusing to run twice: $stamp exists"
patch -p1 -f -F0 -E -i "$diff" || die "the live tree is partly patched; restore from $archive.tgz"
grep -v '^3d:413-inference-pack$' "$here/apply-b.sh" > "$here/apply-b.sh.new" && mv "$here/apply-b.sh.new" "$here/apply-b.sh" || die "applied, but take 3d:413-inference-pack out of apply-b.sh by hand"
printf 'applied 413 and removed it from stack B\n'
