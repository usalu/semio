#!/bin/sh
# usage: run.sh <script.ts> [args]   runs a script of this folder with the repo's bun
here="$(cd "$(dirname "$0")" && pwd)"
s="$1"; shift
cd /Users/ueli/Documents/semio && repo tools exec bun -- "$here/$s" "$@" 2>&1 | grep -v '^\[capacity\]\|^\[tools\]'
