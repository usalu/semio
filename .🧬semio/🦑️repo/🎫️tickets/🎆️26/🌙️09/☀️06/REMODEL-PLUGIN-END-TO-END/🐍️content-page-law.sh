#!/bin/sh
# 📼️ Red then green, under one build lock: every content page of the Model window beside a full trace lane, in ~/.rb/rm without and with the trace room. Restores ~/.rb/rm when it does not compile. Usage (repo root): sh <this file>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_UNIT_CACHE_REMOTE=off
unset SEMIO_TICKET_RUN_STAGE
base="🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin"
files="🪟️window/🦀️.rs
🪟️window/📦️packages/🦀️rust/Cargo.toml
🦀️.rs
⏯️tool-run/⏱️limits-and-job-slot/🦀️.rs
⏯️tool-run/🪧️panel-groups/🦀️.rs
🧪️tests/🔬️tool-run-part-1/📖️reader-windows-and-panel-fixtures/🦀️.rs"
before="$T/🗑️generated/content-page-before"
rm -rf "$before"
echo "$files" | while read -r file; do mkdir -p "$before/$(dirname "$file")"; cp "$HOME/.rb/rm/$base/$file" "$before/$file"; done
restore() { echo "$files" | while read -r file; do cp "$before/$file" "$HOME/.rb/rm/$base/$file"; touch "$HOME/.rb/rm/$base/$file"; done; echo "rm restored"; }
for state in red green; do
  python3 -I "$T/🐍️content-page-stage.py" "$HOME/.rb/rm" $state || { restore; exit 3; }
  echo "== $state $(date +%T)"
  log="$T/🗑️generated/content-page-$state.log"
  sh "$T/🐍️cargo-editor-test.sh" every_content_page_arrives the_window_reconciles --nocapture > "$log" 2>&1
  echo "exit $?"
  grep -E "^error|could not compile|^test |panicked|test result|Credits" -A2 "$log" | cut -c1-400 | head -40
  if grep -qE "^error|could not compile" "$log"; then restore; exit 4; fi
done
