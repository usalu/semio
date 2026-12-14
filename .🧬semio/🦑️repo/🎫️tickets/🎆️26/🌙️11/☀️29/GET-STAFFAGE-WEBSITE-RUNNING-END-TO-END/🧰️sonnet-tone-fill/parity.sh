#!/bin/sh
# usage: parity.sh  (under repo capacity run): projections of the subjects, then the oracle comparison; output in the generated folder
here=$(cd "$(dirname "$0")" && pwd)
export OUT="$here/../🗑️generated/projections.json"
repo tools exec bun -- "$here/projections.ts" 2>&1 | grep "^projections"
repo tools exec bun -- "$here/parity.ts" 2>&1 | grep -v "^\[\|^Run \|capacity\|waits"
