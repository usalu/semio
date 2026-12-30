F=$1; R=/Users/ueli/Documents/semio
for d in "🧰️framework/🔨️modules" "🧰️framework/📦️packages/🟦️typescript" "🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library" "🧪️tests" "✏️s/🧪️tests"; do
  [ -d "$R/$d" ] || { echo "none: $d"; continue; }
  (cd "$R/$d" && find . \( -name node_modules -o -name target \) -prune -o -type f \( -name '*.ts' -o -name '*.json' -o -name '*.mjs' -o -name '*.py' \) -size -40000k -print0) | (cd "$R/$d" && tar cf - --null -T -) 2>/dev/null | (mkdir -p "$F/$d" && cd "$F/$d" && tar xkf - 2>/dev/null)
done
[ -d "$F/node_modules/ajv-formats" ] || { mkdir -p "$F/node_modules"; for m in ajv ajv-formats fast-deep-equal json-schema-traverse fast-uri require-from-string; do s=$(ls -d "$R/node_modules/$m" "$R"/node_modules/.bun/$m@*/node_modules/$m 2>/dev/null | head -1); [ -n "$s" ] && cp -R -L "$s" "$F/node_modules/"; done; }
cd "$F"; $BUN $X/om/shims.ts "$F" "✏️s/🔌️plugins/📕️norm" | tail -3
LS="🧰️framework/📦️packages/🟦️typescript/🚪️io/🪶️sqlite-snapshot/🔢️ieee754" $BUN $X/om/shims.ts "$F" "🧰️framework" | tail -3
