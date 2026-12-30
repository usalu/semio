#!/bin/sh
# usage: hourly-lacks.sh <hours>; every hour live-lacks.py over 60 hours into 🗑️generated/live-lacks.txt; ends as soon as a file is missing that lacks-known.txt does not name and that has been missing for over 20 minutes.
C="$(cd "$(dirname "$0")" && pwd)" || exit 9; n=0
while [ $n -lt "$1" ]; do
  python3 -I "$C/live-lacks.py" 60 > "$C/🗑️generated/live-lacks.txt" 2>&1
  python3 -I - "$C" <<'P' && exit 0
import json,os,sys,time
C=sys.argv[1];K=set(open(C+"/lacks-known.txt",encoding="utf8").read().split("\n")) if os.path.isfile(C+"/lacks-known.txt") else set();M=json.load(open(C+"/🗑️generated/live-lacks.json",encoding="utf8"));N=[(w,m,n,p) for n,(w,m,p) in M.items() if n not in K and time.time()-w/1000>1200 and not os.path.lexists("/Users/ueli/Documents/semio/"+n)]
for w,m,n,p in sorted(N):print(time.strftime("%d %H:%M",time.localtime(w/1000)),m,n[-110:],"<-",p[-60:])
sys.exit(not N)
P
  n=$((n+1)); sleep 3600
done
