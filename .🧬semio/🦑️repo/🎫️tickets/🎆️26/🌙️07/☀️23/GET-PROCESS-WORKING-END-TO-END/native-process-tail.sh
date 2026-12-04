#!/bin/zsh
T=${0:A:h}
G="$T/🗑️generated"
R=${SEMIO_ROOT:?}
A=d1202-native-local-query-close
V=d1202-native-process3d-cut7
[[ ! -e "$G/$A.status" && ! -e "$G/$V.status" ]] || exit 1
( setopt NO_CLOBBER; print -r -- $$ > "$G/$V.inline-strip.claim" ) || exit 1
until [[ -s "$G/d1202-native-archive-census-recheck.status" ]]; do sleep 8; done
export SEMIO_LANGUAGE=en SEMIO_SCHEDULER_DIRECTORY="$G/native-acceptance-scheduler" CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER="$T/native-acceptance-rustc.sh" CARGO_TARGET_DIR="$G/native-tests/target" CARGO_BUILD_BUILD_DIR="$G/native-tests/build" CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off RUST_MIN_STACK=67108864 RUST_TEST_THREADS=1
P="$R/🧰️framework/🛍️products/💻️os/🔨️modules/🔌️plugin/🧵️instance/🌱️initialization/🧪️tests/🪟️native-window/📦️packages/🦀️rust"
test=identity::actual_native_app_closes_with_an_unconsumed_local_query
( cd "$P" && repo capacity run --memory=3072 --cpu=1 -- "$T/hub-cargo.sh" test -p semio-plugin-native-identity-tests --lib "$test" -- --exact ) > "$G/$A.txt" 2>&1
rc=$?
if (( rc == 0 )); then
  rg -q "^test $test \\.\\.\\. ok$" "$G/$A.txt" && rg -q '^test result: ok\. 1 passed; 0 failed' "$G/$A.txt" || rc=1
fi
print -r -- "$rc" > "$G/$A.status"
X="$R/✏️s/🔌️plugins/🏭️process/🗿️artifacts/🧊️process3d"
( cd "$X" && PROCESS3D_LLD_INLINE_STRIP=1 repo capacity run --memory=3072 --cpu=1 -- "$T/hub-cargo.sh" test --no-fail-fast --workspace ) > "$G/$V.txt" 2>&1
rc=$?
print -r -- "$rc" > "$G/$V.status"
exit "$rc"
