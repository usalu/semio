#!/bin/sh
# 📏 Measures one real graph read: runs `repo graph`, samples the RSS of every slice worker and graph-plan process each 2 s into the generated folder.
D="$1"; mkdir -p "$D"
( repo run @semio-tech/process-js:test --dry-run --lang=en >"$D/graph.out" 2>"$D/graph.err"; echo "exit $?" >"$D/graph.exit" ) &
while [ ! -f "$D/graph.exit" ]; do
  ps -axo pid,rss,etime,command | grep -E "slice-pool/worker|graph:slice|slice-worker" | grep -v grep | awk -v t="$(date +%s)" '{print t, $1, $2/1024, $3}' >>"$D/rss.tsv"
  sleep 2
done
