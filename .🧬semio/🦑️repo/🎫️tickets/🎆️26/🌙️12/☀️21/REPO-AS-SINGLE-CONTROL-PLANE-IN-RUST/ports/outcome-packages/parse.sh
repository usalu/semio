#!/bin/sh
# 🔤️ Parses every Rust file of the copy that is newer than the packed base: sh parse.sh <copy> <base.tgz>
export RUSTUP_HOME="${RUSTUP_HOME:-$HOME/.rustup}" RUSTUP_AUTO_INSTALL=0
find "$1/🧰️framework/🛍️products/🦑️repo/🔨️modules" -name '*.rs' -newer "$2" -not -path '*/target/*' -print0 | xargs -0 -P 3 -n 1 sh -c 'out=$(rustfmt --edition 2024 --emit stdout < "$0" 2>&1 >/dev/null | grep -m2 -A1 "^error"); [ -z "$out" ] || printf "%s\n%s\n" "${0##*🔨️modules/}" "$out"'
