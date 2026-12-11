#!/bin/zsh
# FV: sample the replica incoming queue every 120 s into 🗑️generated/fv/queue.tsv
out=${0:A:h}/🗑️generated/fv/queue.tsv
cd /Users/ueli/Documents/semio; export SEMIO_LANGUAGE=en
for i in {1..90}; do
  q=$(SEMIO_LANGUAGE=en repo replica status 2>&1 | grep -oE 'queued: [0-9]+ incoming' | head -1)
  print "$(date +%H:%M:%S)\t$q\t$(ps -o %cpu=,rss= -p 4002 | tr -s ' ')" >> $out
  sleep 120
done
