#!/bin/zsh
# go.sh N : sync next -> release tree, build (moved forward in the queue), site
for d in 🧰️framework ✏️s 🌎️hub; do rsync -a --checksum --delete --exclude node_modules --exclude .cache --exclude target ~/.sbct/next/$d/ ~/.sbct/ccy/$d/; done
python3 -I ~/.sbct/syncsite.py > ~/.sbct/sync.log
( sleep 90; for i in 1 2 3 4 5 6; do t=$(cd /Users/ueli/Documents/semio; SEMIO_LANGUAGE=en repo capacity status 2>&1 | command grep "waiting .* command: wants" | sed -E 's/.*waiting ([^ ]+) command.*/\1/' | head -1); [ -n "$t" ] && (cd /Users/ueli/Documents/semio; SEMIO_LANGUAGE=en repo scheduler prioritize $t >/dev/null 2>&1); sleep 60; done ) &
J=${J:-5} ~/.sbct/rel.sh $1; tail -1 ~/.sbct/rel$1.log
command grep -q "^exit 0" ~/.sbct/rel$1.log || exit 1
~/.sbct/site.sh; echo "go done $(date +%T)"
