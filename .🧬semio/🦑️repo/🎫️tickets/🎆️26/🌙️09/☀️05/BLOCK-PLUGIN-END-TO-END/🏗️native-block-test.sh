#!/usr/bin/env bash
# usage: native-block-test.sh <artifact dim> <package> [<package>...]
# 🧪️ Tests one package at a time through native-block-check.sh, so a package that does not compile cannot hide the others.
here=$(cd "$(dirname "$0")" && pwd); w="✏️s/🔌️plugins/🧱️block/🗿️artifacts/$1"; shift
S=/private/tmp/claude-501/s/068211072079/scratchpad/block-build-lane
for p in "$@"; do
 "$here/🏗️native-block-check.sh" "test-$p" "$w" test -p "$p" --lib --locked --no-fail-fast
 find "$S/b/debug/build/$p" -type f -perm -u+x -delete 2>/dev/null
 df -h / | tail -1
done
