#!/bin/zsh
# 🧪️ Runs the XLSX laws for the audit fixes one after another and deletes the test executables afterwards.
T="$(cd "$(dirname "$0")" && pwd)"; L="$T/🗑️generated/fixes"
export MIN_DISK_GIB=12
for spec in "base-lib:semio-s-artifact-stdio-xlsx-base:--lib" "editor-laws:semio-s-artifact-stdio-xlsx-base:--test editor_laws" "strict-lib:semio-s-artifact-stdio-xlsx-strict:--lib" "transitional-lib:semio-s-artifact-stdio-xlsx-transitional:--lib" "edit-rules:semio-s-artifact-stdio-xlsx:--test edit_rules_laws" "clipboard:semio-s-artifact-stdio-xlsx:--test clipboard_laws"; do
  n=${spec%%:*}; r=${spec#*:}; p=${r%%:*}; a=${r#*:}
  "$T/xlsx-cargo.sh" test -p $p ${=a} > "$L/$n.log" 2>&1; echo "$n exit $?" >> "$L/summary2.log"
  find /Users/ueli/Documents/semio/.cache/b/tmp/xlsx-align/target/debug/deps -maxdepth 1 -type f -perm +111 ! -name "*.*" -newer "$L/$n.log" -delete 2>/dev/null
done
