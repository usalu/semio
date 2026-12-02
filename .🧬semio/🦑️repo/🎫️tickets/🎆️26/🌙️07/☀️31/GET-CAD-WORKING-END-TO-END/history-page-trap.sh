#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
generated="$here/🗑️generated"
dylib="$generated/history-page-trap.dylib"
fixture="$generated/history-page-trap-fixture"
stack="$generated/history-page-trap-runtime.log"
image="$generated/history-page-trap-signed-executable"
xcrun clang -Wall -Wextra -Werror -dynamiclib "$here/history-page-trap.c" -o "$dylib"
xcrun clang -O1 -fno-optimize-sibling-calls -Wall -Wextra -Werror -DCAD_HISTORY_TRAP_FIXTURE "$here/history-page-trap.c" -o "$fixture"
xcrun nm -nm "$fixture" | awk '$NF=="_expose_failure"{print "0x" $1}' > "$generated/history-page-trap-fixture-sites.txt"
repo tools exec --light python -- "$here/history-page-trap.py" "$fixture" "$generated/history-page-trap-fixture-sites.txt"
codesign --verify --strict "$fixture"
result=0
DYLD_INSERT_LIBRARIES="$dylib" "$fixture" > "$stack" 2>&1 || result=$?
test "$result" = 77 || { cat "$stack"; exit 1; }
repo tools exec --light python -- "$here/history-page-stack-symbols.py" "$fixture" "$stack" "$generated/history-page-trap-fixture-sites.txt" > "$generated/history-page-trap-fixture-symbols.txt"
rg -q '_expose_failure' "$generated/history-page-trap-fixture-symbols.txt"
rg -q '_main' "$generated/history-page-trap-fixture-symbols.txt"
printf '%s\n' 'The injected fixture captured the interrupted function and caller'
test "$#" -gt 0 || exit 0
original=$1
cp -cf "$original" "$image"
repo tools exec --light python -- "$here/history-page-trap.py" "$image" "$generated/history-paged-refusal-addresses.txt"
result=0
DYLD_INSERT_LIBRARIES="$dylib" RUST_MIN_STACK=67108864 "$image" --exact context::quick::history_edits_end_to_end --test-threads=1 --nocapture > "$stack" 2>&1 || result=$?
test "$result" = 77 || { tail -n 40 "$stack"; exit 1; }
repo tools exec --light python -- "$here/history-page-stack-symbols.py" "$original" "$stack" "$generated/history-paged-refusal-addresses.txt"
