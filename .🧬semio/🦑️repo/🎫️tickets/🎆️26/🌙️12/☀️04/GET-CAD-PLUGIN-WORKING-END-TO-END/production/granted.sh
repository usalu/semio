#!/usr/bin/env bash
# usage: granted.sh <memory MB> <cpu> <command...>   runs a command under a capacity grant of this machine, its request prioritised
export SEMIO_LANGUAGE=en; m=$1; c=$2; shift 2
repo capacity run --memory=$m --cpu=$c -- "$@" & p=$!
bash '/Users/ueli/Documents/semio/.🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️12/☀️04/GET-CAD-PLUGIN-WORKING-END-TO-END/keep-run-prioritised.sh' $p >/dev/null 2>&1 &
wait $p
