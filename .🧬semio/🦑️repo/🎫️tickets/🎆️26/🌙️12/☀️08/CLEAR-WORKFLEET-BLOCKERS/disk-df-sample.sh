#!/bin/zsh
G=$1; N=${2:-6}
for i in $(seq 1 $N); do
  { date -u +%H:%M:%S; df -k /System/Volumes/Data | tail -1 | awk '{print "dataFreeKiB",$4}'
    for f in ~/.lv.asif ~/.cache/semio/cas.dmg ~/Documents/semio/.cache/b/*/fixed.dmg ~/Library/Caches/semio/state/3f08bbea/b/*/fixed.dmg ~/.l-H403/o/3f08/H481a/.cache/b/*/fixed.dmg; do stat -f '%b %N' $f; done | awk '{printf "img %.2fGiB %s\n",$1*512/2^30,$2}'
    df -k ~/.lv ~/Documents/semio/.cache/b/r/m ~/Documents/semio/.cache/b/d/m ~/.cache/semio/cas | awk 'NR>1{print "vol",$9,"usedKiB",$3,"availKiB",$4}'
  } >> $G/samples.txt
  sleep 120
done
