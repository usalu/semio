#!/bin/zsh
# usage: after-then-many.sh <marker-file> <marker-text> <tag> <tool.ts:asset>…  waits for the marker, then runs many.sh in a grant of its own
D="${0:A:h}"
until [[ -f "$1" ]] && grep -q "$2" "$1"; do sleep 10; done
TAG="$3" repo capacity run --memory=1500 --cpu=1 -- "$D/many.sh" "${@:4}"
