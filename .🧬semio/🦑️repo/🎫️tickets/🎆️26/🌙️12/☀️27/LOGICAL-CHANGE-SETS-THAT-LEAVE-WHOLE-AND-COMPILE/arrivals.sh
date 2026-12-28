#!/bin/zsh
# arrivals.sh: writes every manifest and lock that arrives, with its dependency changes, into arrivals.log of the shared notes; nobody is woken.
SP=/private/tmp/claude-501/s/608961672452/scratchpad; L="/Users/ueli/Library/Application Support/Claude/side-session-notes/local_5108a0e2-4945-4961-84d8-94619e2af0d1/arrivals.log"; cd /Users/ueli/Documents/semio
while true; do python3 -I $SP/any-manifest.py 900 > $SP/arrive.out; sleep 20; { echo "== $(date '+%d %T')"; timeout 170 python3 -I $SP/arrival.py $SP/arrive.out | cut -c1-600 | head -60; } >> "$L"; done
