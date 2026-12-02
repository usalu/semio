#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
if [ "${1:-}" != --granted ]; then exec sh "$here/admit.sh" 512 1 sh "$here/empty-member-fold-probe.sh" --granted; fi
deps="$here/🗑️generated/inverse-pages-deps"
rustc=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc
set -- --edition=2021 -C debuginfo=0 -L "dependency=$deps"
for crate in semio_os_spr:940204ac39a6b055 semio_framework_value:330a25e4376d925d; do
 name=${crate%:*}; hash=${crate#*:}; set -- "$@" --extern "$name=$deps/lib$name-$hash.rmeta" --extern "$name=$deps/lib$name-$hash.rlib"
done
"$rustc" "$@" -o "$here/🗑️generated/empty-member-fold-probe" "$here/empty-member-fold-probe.rs"
export RUST_MIN_STACK=67108864
exec "$here/🗑️generated/empty-member-fold-probe"
