#!/usr/bin/env bash
set -eu

compiler=$1
shift
previous=
for argument in "$@"; do
  if [[ "$previous" == --crate-name && "$argument" == semio_hub_puzzle ]]; then
    exec "$compiler" "$@" -Zthreads=1
  fi
  previous=$argument
done
exec "$compiler" "$@"
