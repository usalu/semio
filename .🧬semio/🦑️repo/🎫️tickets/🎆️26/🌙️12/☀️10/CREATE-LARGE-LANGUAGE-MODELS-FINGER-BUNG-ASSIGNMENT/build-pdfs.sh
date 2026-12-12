#!/usr/bin/env sh
# Compiles de.tex and en.tex of the llm assignment with the real Print class in a stage folder outside the repo and copies the PDFs into this ticket.
# Usage (from the repo root): sh <ticket>/build-pdfs.sh [stage folder]
set -eu
ticket="$(cd "$(dirname "$0")" && pwd)"
stage="${1:-${TMPDIR:-/tmp}/llm-assignment-stage}"
latex="🧰️framework/🛍️products/📓️print/🖋️latex"
source="🎓️teaching/🏛️architecture/🤖️ai/📝️assignment"
mkdir -p "$stage"
cp "$latex"/semio*.sty "$latex"/*.cls "$source"/*.tex "$stage/"
find "🧰️framework/🛍️products/📓️print/🖼️assets/🔤️font" \( -name "*.ttf" -o -name "*.otf" \) | while read -r font; do
  cp "$font" "$stage/$(basename "$font" | sed 's/^[^A-Za-z]*//')"
done
tectonic="$(repo tools list | awk '$1=="tectonic"{print $NF}')"
for language in de en; do
  (cd "$stage" && "$tectonic" "$language.tex" 2>&1 | grep -v "^note: downloading" | grep -i -E "error|overfull|warning: .*undefined" || true)
done
cp "$stage/de.pdf" "$ticket/Fingerübung_Large-Language-Models_de.pdf"
cp "$stage/en.pdf" "$ticket/Finger_Exercise_Large_Language_Models_en.pdf"
echo "[DEBUG] pdfs in $ticket"
