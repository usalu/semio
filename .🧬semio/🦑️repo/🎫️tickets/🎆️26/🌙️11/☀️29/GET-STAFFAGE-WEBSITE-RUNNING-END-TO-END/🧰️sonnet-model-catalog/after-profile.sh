#!/bin/zsh
# usage: after-profile.sh <marker-file> <marker-text> <tag> <asset[:broken]>…  waits for the profile run to finish, then queues the verdicts in a grant of its own
D="${0:A:h}"; G="${D:h}/🗑️generated/sonnet-model-catalog"
until [[ -f "$1" ]] && grep -q "$2" "$1"; do sleep 10; done
TAG="$3" repo capacity run --memory=1500 --cpu=1 -- "$D/verdicts.sh" "${@:4}"
