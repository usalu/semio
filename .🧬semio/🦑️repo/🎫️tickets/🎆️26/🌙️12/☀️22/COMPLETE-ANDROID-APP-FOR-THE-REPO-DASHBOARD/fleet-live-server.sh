#!/bin/sh
# usage: SEMIO_DEVICE_BINARY=<device test server> fleet-live-server.sh; serves this workspace and its fleet for reading on port 7823.
# Prints the path of the access file with the operator and viewer token made for this run; the folder is removed at the end.
set -eu
: "${SEMIO_DEVICE_BINARY:?}"
root=$(cd "$(dirname "$0")/../../../../../../.." && pwd)
export SEMIO_DEVICE_ROOT="$root" SEMIO_DEVICE_PORT="${SEMIO_DEVICE_PORT:-7823}" SEMIO_DEVICE_MINUTES="${SEMIO_DEVICE_MINUTES:-240}"
exec "$SEMIO_DEVICE_BINARY"
