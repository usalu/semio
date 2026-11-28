#!/usr/bin/env bash
T="$(cd "$(dirname "$0")" && pwd)"; G="$T/🗑️generated"
"$T/l5d-gated-run.sh" 9500 7000 "$G/l5d-final-m5.log" --no-fail-fast --lib -p semio-s-artifact-puzzle-5d-mut-any-5
"$T/l5d-gated-run.sh" 9500 7000 "$G/l5d-final-v1.log" --no-fail-fast --lib -p semio-s-artifact-puzzle-5d-v1-unit-tests
