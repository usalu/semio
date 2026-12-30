#!/bin/zsh
# pack.sh DIR : frontend-only repack, frozen to ~/.frz/DIR
cd /Users/ueli/Documents/semio; (for i in 1 2 3; do sleep 45; t=$(SEMIO_LANGUAGE=en repo capacity status 2>&1 | command grep "waiting .* command: wants .* 3500" | sed -E 's/.*waiting ([^ ]+) command.*/\1/' | head -1); [ -n "$t" ] && SEMIO_LANGUAGE=en repo scheduler prioritize $t >/dev/null 2>&1; done) &
SEMIO_LANGUAGE=en repo capacity run --memory=3500 -- ~/.sbct/packcmd.sh > ~/.sbct/pack.log 2>&1; c=$?
command grep -E "^\[site\]|rror" ~/.sbct/pack.log | tail -4 | cut -c1-250; [ $c = 0 ] && python3 -I ~/.sbct/freeze.py $1
