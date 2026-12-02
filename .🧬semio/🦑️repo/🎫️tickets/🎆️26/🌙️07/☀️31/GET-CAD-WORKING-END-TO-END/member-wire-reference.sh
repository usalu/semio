#!/bin/sh
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
deps="$here/🗑️generated/inverse-pages-deps"
rustc=/Users/ueli/.rustup/toolchains/nightly-2026-07-20-aarch64-apple-darwin/bin/rustc
exec "$rustc" --edition=2021 -C debuginfo=0 -L "dependency=$deps" --extern "semio_os_spr=$deps/libsemio_os_spr-940204ac39a6b055.rmeta" --extern "semio_os_spr=$deps/libsemio_os_spr-940204ac39a6b055.rlib" --extern "semio_os_store_backbone=$deps/libsemio_os_store_backbone-400702d32911c066.rmeta" --extern "semio_os_store_backbone=$deps/libsemio_os_store_backbone-400702d32911c066.rlib" -o "$here/🗑️generated/member-wire-reference" "$here/member-wire-reference.rs"
