#!/bin/sh
# 🧪 Editor tests crate, every target, one test per process (own target dir, -j 2, binaries run from the package dir).
S=/private/tmp/claude-501/-Users-ueli--claude-spares-spare-2PiOKb/226a7866-b248-4914-ac53-fb7ecfa60ad0/scratchpad
W="/Users/ueli/Documents/semio/✏️s/🔌️plugins/🪵️sourcing/🗿️artifacts/🗂️curation"
PKG=semio-s-artifact-sourcing-curation-editor-tests
while pgrep -f "bin/cargo build.*wasm32-wasip2" >/dev/null; do sleep 20; done
while [ "$(memory_pressure | sed -n 's/.*free percentage: \([0-9]*\)%.*/\1/p')" -lt 30 ]; do sleep 20; done
export CARGO_TARGET_DIR=/Users/ueli/t/src-editor CARGO_BUILD_BUILD_DIR=/Users/ueli/t/src-editor-b CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= RUSTC_WRAPPER= CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0
cd "$W" || exit 1
cargo test -p $PKG --no-run -j 2 --message-format=json 2>"$S/editor-sweep-build.log" | python3 -c '
import sys,json
for l in sys.stdin:
    try: m=json.loads(l)
    except: continue
    if m.get("reason")=="compiler-artifact" and m.get("executable") and m["target"]["name"] and m["profile"]["test"]:
        print(m["target"]["name"]+" "+m["executable"])
' > "$S/editor-bins.txt"
PD="$W/🏅️standards/🔖️1/🪆️subsets/✳️any/✏️editor/🧪️tests/📦️packages/🦀️rust"
: > "$S/editor-sweep-results.txt"
while read name exe; do
  case "$name" in semio-s-artifact-sourcing-curation-editor-tests|editor_*|pane_smoke|history_*) ;; *) continue;; esac
  (cd "$PD" && "$exe" --list --format terse 2>/dev/null) | sed -n 's/: test$//p' > "$S/editor-list-$name.txt"
  while read t; do
    (cd "$PD" && timeout 900 "$exe" --exact "$t" --test-threads=1 > "$S/editor-t.out" 2>&1); rc=$?
    echo "$rc $name $t" >> "$S/editor-sweep-results.txt"
    [ $rc -ne 0 ] && { echo "=== $name $t (rc $rc)"; tail -40 "$S/editor-t.out"; } >> "$S/editor-sweep-failures.txt"
  done < "$S/editor-list-$name.txt"
done < "$S/editor-bins.txt"
echo done >> "$S/editor-sweep-results.txt"
