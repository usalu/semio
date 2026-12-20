#!/bin/zsh
# 🧮️ Runs cargo for the XLSX workspace with a private ASCII target dir; repo tooling has no sealed graph on this host.
T="$(cd "$(dirname "$0")" && pwd)"; O=/Users/ueli/Documents/semio/.cache/b/tmp/xlsx-e2e
mkdir -p $O
export PATH=$(echo ~/.rustup/toolchains/nightly-*/bin | awk '{print $1}'):$PATH
export CARGO_BUILD_RUSTC=rustc CARGO_BUILD_RUSTC_WRAPPER= CARGO_TARGET_DIR=$O/target CARGO_BUILD_BUILD_DIR=$O/build
export CARGO_PROFILE_DEV_DEBUG=0 CARGO_PROFILE_TEST_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_SPLIT_DEBUGINFO=off CARGO_BUILD_JOBS=${CARGO_BUILD_JOBS:-2}
cd "${CARGO_DIR:-/Users/ueli/Documents/semio/✏️s/🔌️plugins/🗄️stdio/🗿️artifacts/📕️xlsx}" || exit 1
export MIN_DISK_GIB=${MIN_DISK_GIB:-4} ABORT_DISK_GIB=${ABORT_DISK_GIB:-1} SLOTS=${SLOTS:-2}
command=("$T/resource-guard.sh" cargo)
if [[ -n ${CAPACITY_MB:-} ]]; then
  capacity=(repo capacity run "--memory=$CAPACITY_MB" --language=en)
  [[ -z ${CAPACITY_QUEUED_SINCE:-} ]] || capacity+=("--queued-since=$CAPACITY_QUEUED_SINCE")
  command=("${capacity[@]}" -- "${command[@]}")
fi
exec "${command[@]}" "$@"
