#!/bin/sh
# 🔏 The SHA-256 digest of the live catalog file and of the kept landed candidate of every landed plant (landed/<slug>.json, or the slugs given); a live file that was set back to before/<slug>.json is landed again first (land.sh --again), and a line ends with SAME or DIFFERENT: digests.sh [<slug>...]
D="$(cd "$(dirname "$0")" && pwd)"; C="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog/🌳️vegetation"
[ $# -gt 0 ] || set -- $(ls "$D/landed" | sed 's/\.json$//')
for slug in "$@"; do
  A="$C/$slug/🔣️.json"; B="$D/landed/$slug.json"
  cmp -s "$A" "$B" || sh "$D/land.sh" --again "$slug" >&2
  a=$(shasum -a 256 < "$A" | cut -c1-64); b=$(shasum -a 256 < "$B" | cut -c1-64)
  [ "$a" = "$b" ] && echo "$slug live $a landed $b SAME" || echo "$slug live $a landed $b DIFFERENT"
done
