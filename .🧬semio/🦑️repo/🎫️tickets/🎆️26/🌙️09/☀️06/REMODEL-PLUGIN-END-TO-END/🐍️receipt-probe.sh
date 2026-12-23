#!/bin/sh
# 🔬️ Runs the native synthetic-orbit reconstruction in ~/.rb/rm with the receipt refusal naming its numbers, under one build lock; ~/.rb/rm is restored afterwards. Usage (repo root): sh <this file> <test filter>
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️09/☀️06/REMODEL-PLUGIN-END-TO-END"
[ -n "$SEMIO_TICKET_BUILD_LOCKED" ] || { SEMIO_TICKET_BUILD_LOCKED=1 exec /usr/bin/lockf -k "$T/🗑️generated/build.lock" sh "$0" "$@"; }
export SEMIO_TICKET_BUILD_LOCKED=1 SEMIO_UNIT_CACHE_REMOTE=off
unset SEMIO_TICKET_RUN_STAGE
file="$HOME/.rb/rm/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/⏯️tool-run/🧵️instance/🔌️ref-reads-and-extension/🦀️.rs"
cp "$file" "$T/🗑️generated/receipt-probe.before.rs"
trap 'cp "$T/🗑️generated/receipt-probe.before.rs" "$file"; touch "$file"' EXIT INT TERM
python3 -I - "$file" <<'PY'
import sys
p = sys.argv[1]
s = open(p, encoding="utf-8").read()
old = "                ctx.tool_runs.retain_original_receipt(*retained, progress)?;\n"
assert s.count(old) == 1
new = """                if !progress.fits(*retained) || retained.maximum_depth == 0 {
                    eprintln!("[receipt-probe] progress={progress:?} start={retained:?} ceiling={:?} now={}", cx.original_turn_ceiling().0, cx.retained_axes_text());
                }
""" + old
open(p, "w", encoding="utf-8").write(s.replace(old, new))
PY
sh "$T/🐍️cargo-editor-test.sh" "$@" --nocapture > "$T/🗑️generated/receipt-probe.log" 2>&1
echo "exit $?"
grep -E "^error|receipt-probe|transport slot|^test |panicked|test result" -A2 "$T/🗑️generated/receipt-probe.log" | cut -c1-900 | head -40
