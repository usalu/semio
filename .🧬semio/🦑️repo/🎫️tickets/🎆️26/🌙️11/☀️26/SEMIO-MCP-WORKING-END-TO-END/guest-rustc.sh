#!/bin/sh
case "$3" in
  semio_hub_*_component)
    args="$(dirname "$0")/🗑️generated/$3.args"
    compiler=$1
    shift
    if [ "$2" = semio_hub_wfc_component ]; then
      set -- "$@" -Ccodegen-units=128 -Copt-level=0
    fi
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
