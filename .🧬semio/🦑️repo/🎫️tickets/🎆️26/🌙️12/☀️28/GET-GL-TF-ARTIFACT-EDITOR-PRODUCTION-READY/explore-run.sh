#!/bin/sh
# usage: explore-run.sh <action-label> < snippet.js
T="$(cd "$(dirname "$0")" && pwd)"
curl -s --max-time 250 -H "x-action: $1" --data-binary @- "http://localhost:$(cat "$T/🗑️generated/explore/port")/"
