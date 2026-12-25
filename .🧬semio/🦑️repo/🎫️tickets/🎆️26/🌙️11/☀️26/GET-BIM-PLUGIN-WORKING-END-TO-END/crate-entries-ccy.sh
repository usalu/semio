cd "$HOME/.frz/ccy/✏️s/🔌️plugins/🏙️bim" || exit 1
find . -name Cargo.toml -path '*📦️packages*' -not -path '*node_modules*' | while IFS= read -r c; do
  d="$PWD/${c#./}"; d="${d%/Cargo.toml}"
  lib=$(awk '/^\[lib\]/{f=1;next} /^\[/{f=0} f && /^path/{gsub(/.*= *"|"$/,""); print; exit}' "$c")
  [ -z "$lib" ] && continue
  printf '%s\n' "$d/$lib"
done
