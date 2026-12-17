#!/bin/zsh
# 📐️ One controlled stretch of the rust cache image to ${1:-40960} MiB, the same cycle as the doctor grow (uploader stop, nested detach, resize, attach at the canonical mount point, nested attach, grown receipt): pauses the ticket's build drivers given as further arguments, ends every holder of the image, and continues the drivers afterwards.
R=${0:A:h:h:h:h:h:h:h:h}; I=$R/.cache/b/r; M=$I/m; S=$M/u/sealed; MIB=${1:-40960}; shift
drivers=($@)
(( ${#drivers} )) && kill -STOP $drivers
holders() { lsof -t +D $M 2>/dev/null | sort -u }
mkdir -p $M/u/fl && date +%s > $M/u/fl/uploader.stop
ok=0
for i in {1..20}; do
  h=($(holders)); (( ${#h} )) && { kill $h 2>/dev/null; sleep 2; h=($(holders)); (( ${#h} )) && kill -9 $h 2>/dev/null; }
  if mount | grep -q " on $S "; then hdiutil detach $S >/dev/null 2>&1 || continue; fi
  hdiutil detach $M >/dev/null 2>&1 && { ok=1; break; }
  sleep 1
done
(( ok )) || { echo "detach failed"; (( ${#drivers} )) && kill -CONT $drivers; exit 1; }
hdiutil resize -size ${MIB}m $I/fixed.dmg; rc=$?
hdiutil attach -nobrowse -owners on -mountpoint $M $I/fixed.dmg >/dev/null
hdiutil attach -nobrowse -owners on -mountpoint $S $I/s/sealed/fixed.dmg >/dev/null
rm -f $M/u/fl/uploader.stop
(( rc == 0 )) && python3 -I - $I/image.json $MIB <<'EOF'
import json,sys;p,m=sys.argv[1],int(sys.argv[2]);r=json.load(open(p));fs=m*1048576
r.update(size=fs+40960,filesystemBytes=fs,maximumPhysicalBytes=fs+1048576);open(p+".tmp","w").write(json.dumps(r,separators=(",",":")))
import os;os.replace(p+".tmp",p)
EOF
(( ${#drivers} )) && kill -CONT $drivers
df -h $M | tail -1; exit $rc
