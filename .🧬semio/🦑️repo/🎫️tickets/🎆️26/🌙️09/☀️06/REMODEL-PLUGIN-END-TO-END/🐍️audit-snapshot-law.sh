#!/bin/sh
# 📸️ The batched snapshot Pack export and QC/document audit laws: installs the two framework sources into ~/.rb/rm and builds under one build lock, restores on compile failure, then runs without the lock. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
editor="$PWD/$T/🗑️generated/audit-snapshot"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  rm -rf "$editor"; mkdir -p "$editor"
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" || exit $?
  SEMIO_UNIT_CACHE_REMOTE=off exec python3 -I "$T/🐍️run-test-binaries.py" run "$editor" snapshot export qc report quality retained panels photo import a_detailed --nocapture
fi
export SEMIO_UNIT_CACHE_REMOTE=off
files="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/📤️snapshot/🦀️.rs
🧰️framework/🔨️modules/🛂️manifest/🕹️actions/🗃️utility-tool-and-document-actions/🦀️.rs"
backup="$PWD/$T/🗑️generated/audit-snapshot-before"
rm -rf "$backup"; mkdir -p "$backup"
index=0
for file in $files; do index=$((index+1)); cp "$HOME/.rb/rm/$file" "$backup/$index.rs" || exit 3; done
restore() { index=0; for file in $files; do index=$((index+1)); cp "$backup/$index.rs" "$HOME/.rb/rm/$file"; touch "$HOME/.rb/rm/$file"; done; echo "rm restored"; }
for file in $files; do
  python3 -I -c 'import sys;new=open(sys.argv[1],"rb").read().replace(b"\r\n",b"\n");old=open(sys.argv[2],"rb").read();open(sys.argv[2],"wb").write(new.replace(b"\n",b"\r\n") if b"\r\n" in old else new)' "$file" "$HOME/.rb/rm/$file" || { restore; exit 4; }
  touch "$HOME/.rb/rm/$file"
done
CARGO_BUILD_JOBS=2 SEMIO_TICKET_RUN_STAGE="$editor" sh "$T/🐍️cargo-editor-test.sh" editor_audit_build || { restore; exit 4; }
rm -rf "$backup"
