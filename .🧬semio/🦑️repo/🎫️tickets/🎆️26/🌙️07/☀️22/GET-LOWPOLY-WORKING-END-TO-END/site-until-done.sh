#!/bin/zsh
# 🔁️ Repeats site-run.sh until the site is published or the build itself fails, and keeps its memory request at the front of the host queue. Usage: site-until-done.sh [<destination>]   Env: GRANT_MB=2561
here=${0:A:h}; out=$HOME/.lp/data/run.txt; export GRANT_MB=${GRANT_MB:-2561}; cd "${here%%/.🧬semio/*}"
while :; do
  zsh "$here/site-run.sh" "$@" > "$out" 2>&1 & job=$!; marked=""
  while kill -0 $job 2>/dev/null; do
    sleep 6; id=$(SEMIO_LANGUAGE=en repo capacity status 2>/dev/null | grep "waiting .*wants 1 job(s), $GRANT_MB MB" | awk '{print $3}' | head -1)
    [ -n "$id" ] && [ "$id" != "$marked" ] && SEMIO_LANGUAGE=en repo scheduler prioritize $id >/dev/null 2>&1 && marked=$id
  done
  grep -q 'Capacity execution failed\|cancelled\|^$' "$out" && ! grep -q 'Published\|Build failed\|publish failed' "$out" || break
  sleep 5
done
grep -v 'at build time' "$out" | grep -vE '^ +[0-9.]+ ' | grep . | cut -c1-600 | tail -20
