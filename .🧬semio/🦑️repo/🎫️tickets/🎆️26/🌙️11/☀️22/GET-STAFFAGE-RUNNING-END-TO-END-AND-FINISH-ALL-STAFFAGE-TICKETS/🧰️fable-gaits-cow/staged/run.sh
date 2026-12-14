#!/bin/zsh
# run.sh <megabytes> <tool.ts> <args…>: one bun tool under the memory gate
mb="$1"; t="${2:A}"; shift 2
cd /Users/ueli/Documents/semio && repo capacity run --memory="$mb" --language=en -- repo tools exec bun -- "$t" "$@"
