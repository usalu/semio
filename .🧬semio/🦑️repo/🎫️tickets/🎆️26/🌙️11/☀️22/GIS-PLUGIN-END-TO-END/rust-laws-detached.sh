#!/bin/sh
cd /Users/ueli/Documents/semio || exit 1
log="$1"
shift
SEMIO_LANGUAGE=en SEMIO_OFFLOAD=never repo cargo --store=shared --configuration=prototype --parallelism=2 -- test --no-fail-fast "$@" > "$log" 2>&1
echo "exit=$?" >> "$log"
