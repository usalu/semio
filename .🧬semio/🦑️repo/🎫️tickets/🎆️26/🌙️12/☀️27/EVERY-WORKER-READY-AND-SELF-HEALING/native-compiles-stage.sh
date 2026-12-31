#!/bin/sh
# Compiles fleet programs of live with a stage laid over; builds, publishes and installs none. One hub step. Usage: native-compiles-stage.sh <stage> <crate>...
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_CHANGES=off SEMIO_LANGUAGE=en SEMIO_LAND_RUST_REMOTE=never SEMIO_LAND_REMOTE=never
cd /Users/ueli/Documents/semio || exit 2
s="$1"; shift; P=""; for c in "$@"; do P="$P -p $c"; done
timeout --signal=TERM 2520 nice -n 19 repo stage cargo "$HOME/.local/share/semio/$s" --store=shared --configuration=prototype -- check --keep-going --locked $P; a=$?
echo "native compiles with $s exit $a: $*"; exit $a
