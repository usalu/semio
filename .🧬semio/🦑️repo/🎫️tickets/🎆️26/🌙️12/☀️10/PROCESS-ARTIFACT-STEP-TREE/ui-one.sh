#!/bin/sh
# usage: ui-one.sh T name target-args... ; runs one editor test invocation, log in 🗑️generated/ui-one-name.log
T="$1"; n="$2"; shift 2; G="$T/🗑️generated"
repo capacity run --memory=7000 -- repo cargo --store=shared --configuration=prototype -- test -p semio-s-artifact-process-process3d-editor "$@" > "$G/ui-one-$n.log" 2>&1
echo "$n exit=$? $(grep -h 'test result:' "$G/ui-one-$n.log" | tail -1)" >> "$G/ui-one-summary.txt"
