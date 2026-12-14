#!/bin/zsh
# stage.sh <root>: a staged catalog root that holds only the assets of ../landing (manifest copied, registries and style folders linked to the live catalog), for check CLI / export CLI `--catalog <root>` and `measure-root.ts <root>`
here="${0:A:h}"; live="/Users/ueli/Documents/semio/🎓️teaching/🏛️architecture/🧍️staffage/🗂️catalog"; root="$1"
mkdir -p "$root" && cp "$live/🔣️.json" "$root/" || exit 1
for d in 🌤️environments 🎭️styles 🖨️print-profiles; do [[ -e "$root/$d" ]] || ln -s "$live/$d" "$root/$d"; done
for f in "$here"/../landing/*/*/🔣️.json; do
  rel="${${f:h}#$here/../landing/}"; mkdir -p "$root/$rel"; cp "$f" "$root/$rel/🔣️.json"
  [[ -e "$root/$rel/🎭️styles" || ! -d "$live/$rel/🎭️styles" ]] || ln -s "$live/$rel/🎭️styles" "$root/$rel/🎭️styles"
  echo "$(shasum -a 256 < "$f" | cut -c1-16) $rel"
done
