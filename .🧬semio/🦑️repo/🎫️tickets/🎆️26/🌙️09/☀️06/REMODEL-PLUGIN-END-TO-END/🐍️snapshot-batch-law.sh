#!/bin/sh
# 📸️ The batched snapshot Pack export laws: installs the framework source into ~/.rb/rm and builds under one build lock, restores on compile failure, then runs without the lock. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
editor="$PWD/$T/🗑️generated/snapshot-batch"
if [ -z "$SEMIO_TICKET_BUILD_LOCKED" ]; then
  rm -rf "$editor"; mkdir -p "$editor"
  SEMIO_TICKET_BUILD_LOCKED=1 /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" || exit $?
  SEMIO_UNIT_CACHE_REMOTE=off exec python3 -I "$T/🐍️run-test-binaries.py" run "$editor" snapshot --nocapture
fi
export SEMIO_UNIT_CACHE_REMOTE=off
file="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🎞️media/📤️snapshot/🦀️.rs"
backup="$PWD/$T/🗑️generated/snapshot-batch-before.rs"
cp "$HOME/.rb/rm/$file" "$backup"
restore() { cp "$backup" "$HOME/.rb/rm/$file"; touch "$HOME/.rb/rm/$file"; echo "rm restored"; }
python3 -I -c 'import sys;new=open(sys.argv[1],"rb").read().replace(b"\r\n",b"\n");old=open(sys.argv[2],"rb").read();open(sys.argv[2],"wb").write(new.replace(b"\n",b"\r\n") if b"\r\n" in old else new)' "$file" "$HOME/.rb/rm/$file" || { restore; exit 4; }
touch "$HOME/.rb/rm/$file"
SEMIO_TICKET_RUN_STAGE="$editor" sh "$T/🐍️cargo-editor-test.sh" snapshot || { restore; exit 4; }
rm -f "$backup"
