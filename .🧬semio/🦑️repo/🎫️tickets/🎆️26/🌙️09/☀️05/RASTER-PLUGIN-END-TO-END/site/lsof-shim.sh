#!/bin/sh
# Answers the repository's holder query (`-F pc [+f] -- <path>`) without the kernel calls that hang on a dead network mount: lists open files with -b and keeps the holders of the asked path or of anything below it.
# Exit 0 with rows: held. Exit 1: looked and nobody holds it. Exit 2: could not look, which must never count as free. Every other call goes to lsof -b under the same time limit.
target=""; previous=""
for argument in "$@"; do [ "$previous" = "--" ] && target="$argument"; previous="$argument"; done
[ -n "$target" ] || exec /usr/bin/perl -e 'alarm 30; exec @ARGV' /usr/sbin/lsof -b -w "$@"
listing=$(/usr/bin/mktemp "${TMPDIR:-/tmp}/lsof-shim.XXXXXX") || exit 2
trap 'rm -f "$listing"' EXIT
/usr/bin/perl -e 'alarm 30; exec @ARGV' /usr/sbin/lsof -b -w -n -P -F pcn >"$listing" 2>/dev/null
status=$?
if [ "$status" -ne 0 ] || [ "$(/usr/bin/grep -c '^n/' "$listing")" -lt 100 ]; then
  echo "lsof stand-in: the open file listing failed or is incomplete (status $status), holders of $target are unknown" >&2
  exit 2
fi
/usr/bin/awk -v target="$target" '
/^p/ { pid = $0; next }
/^c/ { command = $0; next }
/^n/ { name = substr($0, 2); if ((name == target || index(name, target "/") == 1) && !(pid in seen)) { seen[pid] = 1; print pid; print command; found = 1 } }
END { exit found ? 0 : 1 }' "$listing"
