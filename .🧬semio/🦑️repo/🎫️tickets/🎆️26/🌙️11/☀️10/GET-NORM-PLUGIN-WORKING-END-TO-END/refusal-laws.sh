#!/bin/sh
# 🛂️ usage: refusal-laws.sh <norm> <test kind> [<grant> <jobs>]: runs the mounted refusal law of one norm editor of ~/norm-frozen.
T=$(cd "$(dirname "$0")" && pwd)
case $1 in [0-9]*) stem=en$1 ;; *) stem=$1 ;; esac
KIND=$2 GRANT=${3:-3400} JOBS=${4:-3} exec python3 -I "$T/norm-tests.py" "$1" "~semio-s-artifact-norm-$stem-editor${SUFFIX:-}" a_refused_value
