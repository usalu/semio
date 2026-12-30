#!/bin/sh
here=$(cd "$(dirname "$0")" && pwd)
cd "$here/../../../../../../.." || exit 1
export NATIVE_TYPES_TARGET="$here/🗑️generated/native-types/hub" CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0
exec repo capacity run --memory="${MEMORY:-1700}" --cpu=2 -- "$here/native-types-cargo.sh" test -j2 --offline --locked --manifest-path 🌎️hub/Cargo.toml -p semio-hub-tender-component "$@"
