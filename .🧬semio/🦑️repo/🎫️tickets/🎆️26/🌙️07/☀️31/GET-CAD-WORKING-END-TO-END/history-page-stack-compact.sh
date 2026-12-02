#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
generated="$here/🗑️generated"
original=$1
compact="$generated/history-page-compact"
commands="$generated/history-page-compact.lldb"
stack="$generated/history-page-compact-runtime.log"
cp -c "$original" "$compact"
xcrun strip -u -r "$compact"
codesign --force --sign - "$compact"
otool -l "$original" | awk '/segname __TEXT/{print; for(i=0;i<4;i++){getline;print}exit}' > "$generated/history-page-original-text.txt"
otool -l "$compact" | awk '/segname __TEXT/{print; for(i=0;i<4;i++){getline;print}exit}' > "$generated/history-page-compact-text.txt"
cmp "$generated/history-page-original-text.txt" "$generated/history-page-compact-text.txt"
sed '/^thread backtrace/d' "$generated/history-page-site.lldb" > "$commands"
cat >> "$commands" <<'LLDB'
script thread = target.GetProcess().GetSelectedThread(); print("\n".join(f"CAD-HISTORY-FILE-PC {frame.GetPCAddress().GetFileAddress():#x}" for frame in list(thread)[:28]))
LLDB
xcrun lldb --no-lldbinit --batch -O 'settings set target.preload-symbols false' -O 'settings set symbols.enable-external-lookup false' -s "$commands" "$compact" > "$stack" 2>&1 || { tail -n 30 "$stack"; exit 1; }
rg -q 'stop reason = breakpoint' "$stack" || { tail -n 30 "$stack"; exit 1; }
repo tools exec --light python -- "$here/history-page-stack-symbols.py" "$original" "$stack"
