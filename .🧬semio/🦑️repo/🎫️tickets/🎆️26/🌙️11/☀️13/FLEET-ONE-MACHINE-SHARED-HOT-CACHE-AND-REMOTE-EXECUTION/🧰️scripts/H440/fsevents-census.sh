#!/bin/sh
# usage: fsevents-census.sh   lists the user's processes that have FSEvents.framework mapped (they created at least one stream)
for p in $(ps -u "$(id -u)" -o pid=,comm= | grep -E "/bun$|/node$|Claude Helper|GitKraken|ChatGPT|Electron|/git$|mdworker|cargo|rustc" | awk '{print $1}'); do
  n=$(nice -n 10 vmmap "$p" 2>/dev/null | grep -c "FSEvents.framework")
  [ "$n" -gt 0 ] && echo "$p $(ps -o etime=,rss= -p "$p" | tr -s ' ') $(ps -o comm= -p "$p" | tail -c 50)"
done
