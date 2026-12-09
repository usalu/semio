#!/bin/zsh
# 🧪 Runs the carved editor catalog law crates and the shipped fleet test one at a time, deleting each test binary after its run.
R=/Users/ueli/Documents/semio
T="$R/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️06/ALIGN-XLSX-UI-WITH-THE-SEMIO-WINDOW-MODEL"
O=$R/.cache/b/tmp/xlsx-catalog
L="$T/🗑️generated/catalog"; mkdir -p "$L"
TESTS=(${@:-editor_catalog editor_catalog_stdio_office editor_catalog_stdio editor_catalog_stdio_text editor_catalog_stdio_pdf editor_catalog_stdio_cad editor_catalog_stdio_bim editor_catalog_stdio_semio editor_catalog_stdio_media editor_catalog_stdio_mesh editor_catalog_stdio_image editor_catalog_stdio_binary shipped_fleet})
cd $R; export PATH=$(dirname $(ls -d $R/.cache/b/t/m/bun/*/bun | head -1)):$PATH
for t in $TESTS; do
  HUB_CARGO_OUT=$O MIN_DISK_GIB=4 ABORT_DISK_GIB=3 JOBS=${JOBS:-1} zsh "$T/hub-cargo.sh" "🌎️hub/🧩️compositions/🗄️stdio/📦️packages/🦀️rust" test -p semio-hub-stdio --test $t > "$L/$t.log" 2>&1
  echo "$t exit=$? $(grep -E '^test result:' "$L/$t.log" | tail -1) $(grep -cE '^error(\[|:)' "$L/$t.log") errors"
  find $O -path "*/deps/${t}-*" -type f ! -name '*.d' -delete 2>/dev/null
done
