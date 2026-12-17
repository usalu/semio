#!/bin/zsh
# 🏃️ Runs one logged cargo invocation and appends the exit code; usage: rust-run.sh <log> <cargo args...>
T="$(cd "$(dirname "$0")" && pwd)"; L="$1"; shift
MIN_DISK_GIB=${MIN_DISK_GIB:-15} ABORT_DISK_GIB=${ABORT_DISK_GIB:-6} "$T/rust-cargo.sh" "$@" > "$L" 2>&1
echo "EXIT $?" >> "$L"
