#!/bin/zsh
# usage (cwd = checkout): mirror.sh <out-name> <test-list> <stage>... ; env MODS = space-separated module paths below the library root; every module is mirrored at its own relative place (alias = the path), so tests that name sibling folders find them
T=".🧬semio/🦑️repo/🎫️tickets/🎆️26/🌙️11/☀️13/FLEET-ONE-MACHINE-SHARED-HOT-CACHE-AND-REMOTE-EXECUTION"; R="🧰️framework/🛍️products/🦑️repo/🔨️modules/📚️library"
out=$1; list=$2; shift 2
json=$(python3 -c "import json,sys;print(json.dumps([['L/'+m,'$R/'+m] for m in sys.argv[1:]],ensure_ascii=False))" ${=MODS})
H218_MODULES="$json" python3 "$T/🧰️scripts/H218/make-mirror.py" "$T/🧰️scripts/H218/$out" "$@" > "$list"
