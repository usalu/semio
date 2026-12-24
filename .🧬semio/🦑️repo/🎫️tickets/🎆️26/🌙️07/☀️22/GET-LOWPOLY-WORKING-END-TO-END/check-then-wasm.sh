#!/bin/zsh
# 🏁️ Runs the full check; when every library compiles, builds the browser component as <wasm-name>. Prints a short error digest of both. Usage: check-then-wasm.sh <wasm-name>
here=${0:A:h}; out="$here/🗑️generated"
digest() { grep 'could not compile' "$1" | sort -u | cut -c1-170; echo; awk '/^error/{n=8} n>0{print; n--}' "$1" | grep -vE 'could not compile|^ *(Checking|Compiling)|^ *\|$' | sed -E 's#(🏅️standards/🔖️1/🪆️subsets/✳️any/)#E/#g; s#^( *--> ).*(E/.{0,40}).*(.{70})$#\1\2…\3#' | cut -c1-210 | head -$2; }
zsh "$here/lowpoly-native.sh" check-full artifact check --keep-going --tests --workspace; echo "check exit $?"; digest "$out/check-full.log" 150
if ! grep -qE 'could not compile .*\((lib|bin)\)' "$out/check-full.log" && grep -qE 'Finished|could not compile .*test' "$out/check-full.log"; then
  echo "=== libraries compile: browser component"; zsh "$here/build-component.sh" "$1"; echo "wasm exit $?"; digest "$out/$1.log" 80
fi
tail -3 "$out/lane.txt"
