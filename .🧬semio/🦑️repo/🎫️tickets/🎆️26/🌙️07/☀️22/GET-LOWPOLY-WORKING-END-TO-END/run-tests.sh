#!/bin/zsh
# 🧪️ Runs the native test suites of the named lowpoly crates through the lane, without debug info so that they fit the disk. Usage: run-tests.sh <name> [<crate suffix>...]   (no suffix = every crate)
here=${0:A:h}; name=$1; shift; crates=()
[ $# -eq 0 ] && { set -- model mutations model-diff mut-geometry mut-objects mut-paint mut-laws engine io commands options panels modes viewer editor config view kit presence inferences examples; crates=(-p semio-s-artifact-lowpoly-lowpoly); }
for suffix in "$@"; do crates+=(-p "semio-s-artifact-lowpoly-lowpoly-$suffix"); done
SYNC=${SYNC:-1} zsh "$here/lowpoly-native.sh" "$name" artifact test --no-fail-fast --config profile.dev.debug=0 --config 'profile.dev.strip="symbols"' --config profile.dev.incremental=false "${crates[@]}"; code=$?
grep -E '^error|^test .*FAILED|panicked at|test result' "$here/🗑️generated/$name.log" | cut -c1-240 | tail -60; exit $code
