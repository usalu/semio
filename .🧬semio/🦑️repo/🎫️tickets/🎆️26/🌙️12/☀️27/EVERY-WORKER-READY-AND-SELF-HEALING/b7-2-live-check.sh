#!/usr/bin/env bash
# On b7-2 over the present live tree: types of every changed TypeScript file, then the 27 declared tests the landing limit leaves out. Exit 0 only when both pass.
set -uo pipefail
export SEMIO_REPO_SELF_REINSTALL=off NO_COLOR=1
T="$(cd "$(dirname "$0")" && pwd)"; N="$HOME/Library/Application Support/Claude/side-session-notes/local_5108a0e2-4945-4961-84d8-94619e2af0d1/dropped-tests-b7-2.json"
cd /Users/ueli/Documents/semio || exit 100
python3 -I "$T/b7-2-live-compose.py" || exit 100
C="$HOME/.local/share/semio/b7-2-live-check-stage"
echo "== typecheck $(date +%H:%M:%S)"; nice -n 15 repo stage typecheck "$C" --language en; types=$?; echo "== typecheck exit $types $(date +%H:%M:%S)"
python3 -I -c 'import json,sys; sys.stdout.write("\0".join(json.load(open(sys.argv[1]))["dropped"])+"\0")' "$N" | xargs -0 nice -n 15 repo stage test "$C" --language en --; tests=$?
echo "== tests exit $tests $(date +%H:%M:%S)"
[ $types -eq 0 ] && [ $tests -eq 0 ]
