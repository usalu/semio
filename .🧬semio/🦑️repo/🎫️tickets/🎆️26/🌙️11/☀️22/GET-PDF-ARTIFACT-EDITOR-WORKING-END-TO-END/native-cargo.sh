#!/bin/sh
set -eu
ticket=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
root=$(CDPATH= cd -- "$ticket/../../../../../../.." && pwd)
export PDF_NATIVE_CARGO_WORKSPACE="${NATIVE_CARGO_DIR:-$root/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📖️pdf}"
export CARGO_BUILD_JOBS="${CARGO_BUILD_JOBS:-3}"
export RUST_TEST_THREADS="${RUST_TEST_THREADS:-$CARGO_BUILD_JOBS}"
python=$(command -v python3 || command -v python)
exec "$python" "$ticket/check-current-build.py" "lane-${NATIVE_CARGO_LANE:-0}" "$@"
