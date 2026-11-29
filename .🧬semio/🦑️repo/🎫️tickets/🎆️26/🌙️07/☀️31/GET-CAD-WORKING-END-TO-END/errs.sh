#!/bin/sh
# usage: errs.sh <log>  -> unique compact errors
grep -E '^[^ ]*: error|^error' "$1" | sed -E 's|🏅️standards/🔖️1/🪆️subsets/✳️any/||; s|✏️editor/📦️packages/🦀️rust/../../||; s|🧪️tests/🔬️unit/||' | sort -u | cut -c1-${2:-260}
