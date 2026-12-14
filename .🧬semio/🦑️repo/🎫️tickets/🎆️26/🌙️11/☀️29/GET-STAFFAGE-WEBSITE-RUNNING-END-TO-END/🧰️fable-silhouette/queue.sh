#!/bin/sh
# 🚦 Runs each argument as one sh command line under its own small capacity grant, one after the other: queue.sh <MB> <command line>...
mb="$1"; shift
for line in "$@"; do repo capacity run --memory="$mb" -- sh -c "$line"; echo "queue exit $? : $line" | cut -c1-200; done
