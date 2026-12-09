#!/bin/sh
# Prints (and with LAND=1 RUN14_ENDED=1 performs) the landing of the bounded-heap set: whole files in dependency order (set.files), each swapped by one rename.
# Re-hashes every target right before moving it and refuses the whole landing when a live file differs from the base recorded in set.base.sha (merge by hand, then re-derive); new files must not exist yet. Runs the load check and the equivalence check first.
HERE="$(cd "$(dirname "$0")" && pwd)"; BUILD="/Users/ueli/Documents/semio/🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library/🏗️build"
BUN="${BUN:-/Users/ueli/Documents/semio/.cache/b/t/m/bun/90987a3a16d7db556d886ac3d551e7b6d3edf0a1cf43acaed622e8676be1d12f/bun}"
GRAPH="${GRAPH:-/Users/ueli/Documents/semio/.cache/f/closure-graph}"
if [ "$LAND" = "1" ] && [ "$RUN14_ENDED" != "1" ]; then echo "REFUSED: set RUN14_ENDED=1 only once BIM activation run 14 is no longer alive"; exit 2; fi
"$BUN" "$HERE/land-check.mjs" || { echo "REFUSED: the load check failed"; exit 1; }
digest(){ "$BUN" "$HERE/land-equivalence.mjs" "$GRAPH" "$1" | grep -o 'headDigest[^,]*' | grep -o '[0-9a-f]\{16\}'; }
A="$(digest real)"; S="$(digest staged)"
[ -n "$A" ] && [ "$A" = "$S" ] || { echo "REFUSED: the staged graph saves different bytes ($A vs $S)"; exit 1; }
stale=0
while IFS= read -r f; do
  [ -n "$f" ] || continue; target="$BUILD/$f"; base="$(grep -F "  $f" "$HERE/set.base.sha" | cut -d' ' -f1)"
  if [ "$base" = "-" ]; then [ ! -e "$target" ] || { echo "EXISTS since the set was derived: $f"; stale=1; }
  else cur="$(shasum -a 256 "$target" 2>/dev/null | cut -d' ' -f1)"; [ "$base" = "$cur" ] || { echo "LIVE CHANGED since the set was derived: $f (merge by hand)"; stale=1; }; fi
done < "$HERE/set.files"
[ "$stale" = "0" ] || { echo "REFUSED: re-derive the set first"; exit 1; }
while IFS= read -r f; do
  [ -n "$f" ] || continue; target="$BUILD/$f"; src="$HERE/land/$f"
  [ -f "$src" ] || { echo "MISSING $f"; exit 1; }
  if [ "$LAND" = "1" ]; then
    base="$(grep -F "  $f" "$HERE/set.base.sha" | cut -d' ' -f1)"; cur="$(shasum -a 256 "$target" 2>/dev/null | cut -d' ' -f1)"
    if [ "$base" = "-" ]; then [ ! -e "$target" ] || { echo "EXISTS $f"; exit 1; }; else [ "$base" = "$cur" ] || { echo "LIVE CHANGED just now: $f"; exit 1; }; fi
    mkdir -p "$(dirname "$target")"; cp "$src" "$target.landing" && mv "$target.landing" "$target" && echo "landed $f"
  else echo "would land $f"; fi
done < "$HERE/set.files"

while IFS= read -r f; do
  [ -n "$f" ] || continue; target="$BUILD/$f"; [ -e "$target" ] || continue
  base="$(grep -F "  $f" "$HERE/set.base.sha" | cut -d' ' -f1)"; cur="$(shasum -a 256 "$target" | cut -d' ' -f1)"
  [ "$base" = "$cur" ] || { echo "LIVE CHANGED, not removed: $f"; continue; }
  if [ "$LAND" = "1" ]; then rm "$target" && echo "removed $f"; else echo "would remove $f"; fi
done < "$HERE/set.remove"
