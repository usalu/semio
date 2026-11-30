#!/bin/bash
# usage: carve-en1997-energy-run.sh <name> <memory-MiB> <workspace-dir> <cargo args...> ; one-worker cargo run through the interactive capacity gate; log and exit status under 🗑️generated/carve-2026-11-29.
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated/carve-2026-11-29"
name=$1; mem=$2; dir=$3; shift 3
cd "$dir" || exit 1
date +%s000 > "$G/$name.since"
SEMIO_HOST_CAPACITY_PRIORITY=interactive repo capacity run --memory="$mem" --cpu=1 -- repo cargo --offload=never --store=shared --configuration=prototype --parallelism=1 -- "$@" > "$G/$name.log" 2>&1
echo "exit $?" > "$G/$name.status"
