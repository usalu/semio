#!/bin/sh
# Compiles every fleet program of live without building, publishing or installing one. One hub step; a second call goes on where the first ended. Usage: native-compiles.sh <crate>...
export SEMIO_REPO_SELF_REINSTALL=off SEMIO_REPO_CHANGES=off SEMIO_LANGUAGE=en
cd /Users/ueli/Documents/semio || exit 2
P="";for c in "$@";do P="$P -p $c";done
timeout --signal=TERM 2520 nice -n 10 repo cargo --store=shared --configuration=prototype -- check --locked $P; a=$?
echo "native compiles exit $a: $*"; exit $a
