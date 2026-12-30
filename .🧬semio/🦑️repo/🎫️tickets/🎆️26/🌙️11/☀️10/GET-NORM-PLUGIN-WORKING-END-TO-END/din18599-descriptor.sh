#!/bin/sh
# 🪪️ usage: din18599-descriptor.sh: proves that the descriptor of the DIN 18599 editor of ~/norm-frozen can be registered, by a test appended for this one run.
T=$(cd "$(dirname "$0")" && pwd)
file="$HOME/norm-frozen/✏️s/🔌️plugins/📕️norm/🗿️artifacts/⚡️din18599/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🦀️.rs"
keep="$T/🗑️generated/rustB/din18599-editor.keep"
mkdir -p "$T/🗑️generated/rustB"
cp -p "$file" "$keep"
trap 'cp -p "$keep" "$file"; touch "$file"' EXIT INT TERM
printf '\n#[cfg(test)]\n#[test]\nfn zz_descriptor_starts() {\n    let _ = semio_plugin::plugin_app_close_prelude::editor_registration::<Din18599PlayApp>(create_din18599_app());\n}\n' >>"$file"
JOBS=${JOBS:-2} GRANT=${GRANT:-2600} KIND=--lib python3 -I "$T/norm-tests.py" din18599 "~semio-s-artifact-norm-din18599-editor" zz_descriptor_starts
grep -h 'zz_descriptor_starts \.\.\.' "$T"/🗑️generated/rustB/test-din18599-*.txt
