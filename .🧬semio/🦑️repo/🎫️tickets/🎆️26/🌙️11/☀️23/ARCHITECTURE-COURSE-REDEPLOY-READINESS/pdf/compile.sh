#!/bin/sh
# 🖨️ Compiles an architecture assignment PDF with the cached pinned tectonic into 🗑️generated/pdf: compile.sh <leaf> <lang>
set -e
R=$(cd "$(dirname "$0")/../../../../../../../.." && pwd)
T="$(cd "$(dirname "$0")/.." && pwd)/🗑️generated/pdf/$1-$2"
P="$R/🧰️framework/🛍️products/📓️print"
F="$P/🖼️assets/🔤️font"
A="$R/🎓️teaching/🏛️architecture/$1/📝️assignment"
rm -rf "$T" && mkdir -p "$T"
cp "$P/🖋️latex/"*.cls "$P/🖋️latex/"*.sty "$T/"
cp "$F/🅰️anta/🅰️Anta-Regular.ttf" "$T/Anta-Regular.ttf"
cp "$F/🖥️share-tech-mono/💻️ShareTechMono-Regular.ttf" "$T/ShareTechMono-Regular.ttf"
cp "$F/😀️noto-emoji/😀️NotoEmoji-Regular.ttf" "$T/NotoEmoji-Regular.ttf"
cp "$F/🌏️noto-sans-cjk-sc/🌏️NotoSansCJKsc-Regular.otf" "$T/NotoSansCJKsc-Regular.otf"
find "$A" -maxdepth 1 -type f -exec cp {} "$T/" \;
cd "$T"
"$R/.cache/b/t/m/print/tectonic/aarch64-apple-darwin/tectonic" -X compile "$2.tex" --keep-logs 2>&1 | grep -E "warning|error" || true
test -s "$2.pdf"
