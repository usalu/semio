#!/bin/sh
# One gated cargo run against STAGE-ALL: integration-check.sh <log> <cargo args...>
T="$(cd "$(dirname "$0")" && pwd)"; cd /Users/ueli/Documents/semio
log="$T/🗑️generated/integration/$1"; shift
repo stage cargo "$T/STAGE-ALL" --store=shared --configuration=prototype --language=en -- "$@" > "$log" 2>&1
echo "exit $?"
