#!/bin/sh
# 🏗️ Compiles an architecture assignment with the cached pinned tectonic, reports box warnings and rasterizes its pages: compile.sh <leaf> <lang> [dpi]
set -e
H="$(cd "$(dirname "$0")" && pwd)"
R=$(cd "$H/../../../../../../.." && pwd)
T="$H/🗑️generated/$1-$2"
P="$R/🧰️framework/🛍️products/📓️print"
F="$P/🖼️assets/🔤️font"
A="$R/🎓️teaching/🏛️architecture/$1/📝️assignment"
rm -rf "$T" && mkdir -p "$T/assets/logo/luh"
cp "$P/🖋️latex/"*.cls "$P/🖋️latex/"*.sty "$T/"
cp "$P/🖼️assets/🪧️logo/🎓️luh/☀️logo.png" "$T/assets/logo/luh/logo.png"
cp "$F/🅰️anta/🅰️Anta-Regular.ttf" "$T/Anta-Regular.ttf"
cp "$F/🖥️share-tech-mono/💻️ShareTechMono-Regular.ttf" "$T/ShareTechMono-Regular.ttf"
cp "$F/😀️noto-emoji/😀️NotoEmoji-Regular.ttf" "$T/NotoEmoji-Regular.ttf"
cp "$F/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf" "$T/NotoSansCJKsc-Regular.otf"
find "$A" -maxdepth 1 -type f -exec cp {} "$T/" \;
if [ -f "$A/icons.json" ]; then
  python3 -c "import json,sys;[print(r['source']+'\t'+r['output']+'\t'+str(r['width'])) for r in json.load(open(sys.argv[1]))['resources']]" "$A/icons.json" | while IFS="$(printf '\t')" read -r s o w; do swift "$H/svg.swift" "$R/$s" "$T/$o" "$w"; done
fi
X=$(find "$R/.cache/b" -maxdepth 6 -path "*/m/print/tectonic/*/tectonic" -type f | head -1)
cd "$T"
"$X" -X compile "$2.tex" --keep-logs > "$T/tectonic.txt" 2>&1 || { tail -40 "$T/tectonic.txt"; exit 1; }
grep -E "warning|error" "$T/tectonic.txt" || true
echo "pages: $(swift -e 'import PDFKit; print(PDFDocument(url: URL(fileURLWithPath: CommandLine.arguments[1]))!.pageCount)' "$T/$2.pdf" 2>/dev/null)"
swift "$H/rasterize.swift" "$T/$2.pdf" "$T/png" "${3:-110}"
