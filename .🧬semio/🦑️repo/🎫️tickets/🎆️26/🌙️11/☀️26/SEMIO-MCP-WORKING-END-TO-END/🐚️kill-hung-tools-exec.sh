#!/bin/sh
# kills `repo tools exec --light` processes that outlive 3 minutes with no child (hung pipe readers)
while [ ! -f "🗑️generated/$1-last.txt" ]; do
  ps -axo pid=,etime=,command= | grep "repo tools exec --light" | grep -v grep | while read pid et rest; do
    case "$et" in *:*:*) kill "$pid";; [0-9][0-9]:*) m=${et%%:*}; [ "$m" -ge 3 ] && kill "$pid";; esac
  done
  sleep 30
done
