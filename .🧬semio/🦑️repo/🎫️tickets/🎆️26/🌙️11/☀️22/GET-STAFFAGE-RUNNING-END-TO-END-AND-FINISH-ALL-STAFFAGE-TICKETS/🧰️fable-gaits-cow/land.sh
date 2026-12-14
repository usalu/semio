#!/bin/zsh
# land.sh: copies every file of ./landing over its live catalog file, once and only where the live file still is the before-version of ./before (or already the landing version); prints the digests
here="${0:A:h}"; live="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"
d() { shasum -a 256 < "$1" | cut -c1-16 }
for f in "$here"/landing/*/*/🔣️.json; do rel="${f#$here/landing/}"
  now="$(d "$live/$rel")"
  if [[ "$now" == "$(d "$f")" ]]; then echo "landed already $now $rel"
  elif [[ "$now" == "$(d "$here/before/$rel")" ]]; then cp "$f" "$live/${rel:h}/.landing.tmp" && mv "$live/${rel:h}/.landing.tmp" "$live/$rel" && echo "landed $now -> $(d "$live/$rel") $rel"
  else echo "REFUSED live $now is neither before nor landing: $rel"; fi
done
