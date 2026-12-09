#!/bin/sh
HERE="$(cd "$(dirname "$0")" && pwd)"
node --experimental-strip-types --import "file://$HERE/register.mjs" "$@" 2>&1 | grep -v "ExperimentalWarning\|trace-warnings"
