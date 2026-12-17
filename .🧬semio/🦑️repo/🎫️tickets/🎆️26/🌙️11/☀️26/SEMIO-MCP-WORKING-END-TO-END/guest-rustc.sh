#!/bin/sh
if [ -z "${RUSTUP_TOOLCHAIN:-}" ]; then
    workspace_pin="$(dirname "$0")/../../../../../../../rust-toolchain.toml"
    RUSTUP_TOOLCHAIN="$(sed -n 's/^channel = "\([^"]*\)"$/\1/p' "$workspace_pin")"
    [ -n "$RUSTUP_TOOLCHAIN" ] || exit 1
    export RUSTUP_TOOLCHAIN
fi

case "$3" in
  semio_hub_*_component)
    args="$(dirname "$0")/🗑️generated/$3.args"
    compiler=$1
    shift
    printf '%s\n' "$@" -Zno-parallel-backend >"$args" || exit 1
    attempts=0
    while :; do
      "$compiler" "$@" -Zno-parallel-backend
      status=$?
      case "$status" in
        137|143) attempts=$((attempts+1)); [ "$attempts" -lt 3 ] || exit "$status"; sleep 4 ;;
        *) exit "$status" ;;
      esac
    done ;;
  *) exec "$@" ;;
esac
