#!/usr/bin/env sh
# Compiles the assignment cover with the real class in a scratch stage outside the repo and renders page 1 as PNG into the ticket's generated folder.
# Usage (from the repo root): sh <ticket>/cover-preview.sh <model.tex> [light|dark] [stage folder]
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
model="$1"
theme="${2:-light}"
stage="${3:-${TMPDIR:-/tmp}/llm-cover-stage}"
latex="🧰️framework/🛍️products/📓️print/🖋️latex"
mkdir -p "$stage" "$ticket/🗑️generated"
cp "$latex"/semio*.sty "$latex"/*.cls "$stage/"
find "🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font" \( -name "*.ttf" -o -name "*.otf" \) | while read -r font; do
  cp "$font" "$stage/$(basename "$font" | sed 's/^[^A-Za-z]*//')"
done
cp "$model" "$stage/model.tex"
sed "s/THEME/$theme/" "$ticket/draft-harness.tex" > "$stage/cover-$theme.tex"
tectonic="$(repo tools list | awk '$1=="tectonic"{print $NF}')"
(cd "$stage" && "$tectonic" "cover-$theme.tex" 2>&1 | grep -v "^note: downloading" | tail -5)
sips -s format png -Z "${COVER_PIXELS:-1500}" "$stage/cover-$theme.pdf" --out "$ticket/🗑️generated/cover-$theme.png" >/dev/null
echo "[DEBUG] $ticket/🗑️generated/cover-$theme.png"
